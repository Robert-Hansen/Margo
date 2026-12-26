//! The line on which Twitch tells what happens, so that nothing has to be asked again and
//! again. A thread waits on it and passes everything on.
use crate::News;
use reqwest::Url;
use serde_json::Value;
use std::{
    net::{Shutdown, TcpStream, ToSocketAddrs},
    sync::mpsc::Sender,
    time::Duration,
};
use tungstenite::Message;

const CONNECT: Duration = Duration::from_secs(8);
/// Twitch says something at least every 30 seconds, or the line is dead.
const SILENCE: Duration = Duration::from_secs(45);

/// Ends when it is dropped, and the thread with it.
pub struct Socket {
    /// Tells its messages from those of an older one.
    pub number: u64,
    stream: TcpStream,
}

impl Drop for Socket {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

pub enum Heard {
    Message(Value),
    Lost,
}

pub fn open(url: &str, number: u64, news: Sender<News>) -> Option<Socket> {
    let place = Url::parse(url).ok()?;
    let host = place.host_str()?;
    let mut all = (host, place.port_or_known_default()?)
        .to_socket_addrs()
        .ok()?;
    let stream = all.find_map(|a| TcpStream::connect_timeout(&a, CONNECT).ok())?;
    let _ = stream.set_read_timeout(Some(SILENCE));
    let _ = stream.set_write_timeout(Some(CONNECT));
    let (ours, url) = (stream.try_clone().ok()?, url.to_owned());
    std::thread::Builder::new()
        .name("twitch-socket".into())
        .spawn(move || {
            listen(&url, stream, number, &news);
            let _ = news.send(News::Socket(number, Heard::Lost));
        })
        .ok()?;
    Some(Socket {
        number,
        stream: ours,
    })
}

fn listen(url: &str, stream: TcpStream, number: u64, news: &Sender<News>) {
    let Ok((mut socket, _)) = tungstenite::client_tls(url, stream) else {
        return;
    };
    // Reading also answers the pings of Twitch.
    while let Ok(m) = socket.read() {
        let Message::Text(text) = m else { continue };
        if let Ok(v) = serde_json::from_str(text.as_str())
            && news.send(News::Socket(number, Heard::Message(v))).is_err()
        {
            return;
        }
    }
}
