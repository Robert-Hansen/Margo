//! The line on which a console tells who rings and what its cameras notice.
use crate::{News, api::Api};
use serde_json::Value;
use std::{
    net::{Shutdown, TcpStream, ToSocketAddrs},
    sync::{Arc, mpsc::Sender},
    time::Duration,
};
use tungstenite::{
    Connector, Message, client::IntoClientRequest, client_tls_with_config, http::HeaderValue,
};

const CONNECT: Duration = Duration::from_secs(6);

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
    let _ = stream.set_read_timeout(Some(CONNECT));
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
    let Ok(patient) = stream.try_clone() else {
        return;
    };
    let Ok((mut socket, _)) = client_tls_with_config(request, stream, None, Some(connector)) else {
        return;
    };
    // Nobody may ring for days, so silence says nothing.
    let _ = patient.set_read_timeout(None);
    while let Ok(m) = socket.read() {
        let Message::Text(text) = m else { continue };
        if let Ok(v) = serde_json::from_str(text.as_str())
            && news.send(News::Socket(number, Heard::Message(v))).is_err()
        {
            return;
        }
    }
}
