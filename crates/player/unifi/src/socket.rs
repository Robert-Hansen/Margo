//! The line on which a console tells who rings and what its cameras notice.
use crate::{News, api::Api};
use serde_json::Value;
use std::{
    io::ErrorKind::{TimedOut, WouldBlock},
    net::{Shutdown, TcpStream, ToSocketAddrs},
    sync::{Arc, mpsc::Sender},
    time::Duration,
};
use tungstenite::{
    Connector, Error, Message, client::IntoClientRequest, client_tls_with_config, http::HeaderValue,
};

const CONNECT: Duration = Duration::from_secs(6);
/// How long nothing may come before the console is asked whether it is still there. A line that
/// broke while the computer slept would stay open for hours otherwise, and nobody would ring.
const QUIET: Duration = if cfg!(test) {
    Duration::from_millis(200)
} else {
    Duration::from_secs(30)
};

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

pub fn open(api: &Api, number: u64, news: Sender<News>) -> Option<Socket> {
    let mut request = api.events().into_client_request().ok()?;
    let key = HeaderValue::from_str(&api.key).ok()?;
    request.headers_mut().insert("X-API-KEY", key);
    let place = request.uri().clone();
    let secure = place.scheme_str() == Some("wss");
    let port = place.port_u16().unwrap_or(if secure { 443 } else { 80 });
    let mut all = (place.host()?, port).to_socket_addrs().ok()?;
    let stream = all.find_map(|a| TcpStream::connect_timeout(&a, CONNECT).ok())?;
    let _ = stream.set_write_timeout(Some(CONNECT));
    let ours = stream.try_clone().ok()?;
    let connector = if secure {
        Connector::Rustls(Arc::new(api.trust.config()?))
    } else {
        Connector::Plain
    };
    std::thread::Builder::new()
        .name("unifi-socket".into())
        .spawn(move || {
            listen(request, stream, connector, number, &news);
            let _ = news.send(News::Socket(number, Heard::Lost));
        })
        .ok()?;
    Some(Socket {
        number,
        stream: ours,
    })
}

fn listen(
    request: tungstenite::http::Request<()>,
    stream: TcpStream,
    connector: Connector,
    number: u64,
    news: &Sender<News>,
) {
    // A copy of the stream would not do: on Windows each has a limit of its own.
    let _ = stream.set_read_timeout(Some(QUIET));
    let Ok((mut socket, _)) = client_tls_with_config(request, stream, None, Some(connector)) else {
        return;
    };
    let mut asked = false;
    loop {
        let m = match socket.read() {
            Ok(m) => m,
            // Nobody may ring for days, so silence says nothing. No answer does.
            Err(Error::Io(e)) if matches!(e.kind(), WouldBlock | TimedOut) && !asked => {
                if socket.send(Message::Ping(Default::default())).is_err() {
                    return;
                }
                asked = true;
                continue;
            }
            Err(_) => return,
        };
        asked = false;
        let Message::Text(text) = m else { continue };
        if let Ok(v) = serde_json::from_str(text.as_str())
            && news.send(News::Socket(number, Heard::Message(v))).is_err()
        {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, sync::mpsc::channel, time::Instant};

    /// Listens to a console that answers for a while, or not at all.
    fn visit(answers: Duration) -> Duration {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let place = door.local_addr().unwrap();
        let (over, wait) = channel::<()>();
        let console = std::thread::spawn(move || {
            let mut line = tungstenite::accept(door.accept().unwrap().0).unwrap();
            let began = Instant::now();
            while began.elapsed() < answers && line.read().is_ok() {}
            let _ = wait.recv();
        });
        let request = format!("ws://{place}/").into_client_request().unwrap();
        let stream = TcpStream::connect(place).unwrap();
        let (news, _heard) = channel();
        let began = Instant::now();
        listen(request, stream, Connector::Plain, 1, &news);
        drop(over);
        console.join().unwrap();
        began.elapsed()
    }

    #[test]
    fn a_line_ends_only_when_nobody_answers() {
        assert!(visit(Duration::ZERO) < Duration::from_secs(5));
        assert!(visit(QUIET * 5) > QUIET * 5);
    }
}
