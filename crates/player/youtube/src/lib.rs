mod api;
mod login;
mod requests;
mod resume;
mod shelves;
mod worker;

pub use login::run;

use login::Request;
use margo_player_engine::follow_language;
use margo_player_transport as transport;
use serde_json::Value;
use std::{
    io::{self, BufRead},
    sync::{
        Arc,
        mpsc::{self, Sender},
    },
    thread,
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
use worker::Prepared;

enum Message {
    Command(Value),
    Verify(
        login::Session,
        Sender<std::result::Result<Box<Verified>, Unverified>>,
    ),
    /// YouTube no longer accepts the login in use.
    Lapsed,
    /// The answer to a renewal, with the epoch it was asked in.
    Renewed(u64, std::result::Result<Box<Verified>, Unverified>),
    Restored(std::result::Result<Box<Message>, Unverified>),
    Verified(Box<Verified>),
    Switched(u64, Option<Box<Verified>>),
    Failure(&'static str),
    /// The turn it was asked for, where it starts, and whether the song is new.
    Media(u64, u64, bool, api::Result<Ready>),
    Event(u64, Value),
    /// The next song is loaded. The number tells it from songs asked for later.
    Prepared(u64, Prepared),
    Exit,
}

/// A song and its sound from the requested point on.
type Ready = (Arc<transport::Song>, transport::Audio);

/// Why a session could not be confirmed.
#[derive(Clone, Copy, PartialEq)]
enum Unverified {
    /// YouTube Music could not be reached, so the session may still be good.
    Offline,
    Refused,
}

/// A session YouTube Music confirmed.
struct Verified {
    client: api::Account,
    session: login::Session,
    name: String,
    handle: Option<String>,
    save: bool,
}

impl Verified {
    /// Tells one account's or channel's saved queue from another's.
    fn owner(&self) -> String {
        let who = self.handle.as_ref().unwrap_or(&self.name);
        format!("{who}/{}", self.session.page.as_deref().unwrap_or(""))
    }
}

fn start(proxy: EventLoopProxy<Request>) -> Sender<Message> {
    let (tx, rx) = mpsc::channel();
    let input = tx.clone();
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(msg) = serde_json::from_str::<Value>(&line) {
                follow_language(&msg);
                if input.send(Message::Command(msg)).is_err() {
                    return;
                }
            }
        }
        let _ = input.send(Message::Exit);
    });
    let queue = tx.clone();
    thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            // Some of these may wait for a renewed login.
            .max_blocking_threads(24)
            .enable_all()
            .build();
        // Declared after the runtime, which can wait long for its last requests when it goes.
        let quit = proxy.clone();
        let _last = Last(move || {
            let _ = quit.send_event(Request::Quit);
        });
        if let Ok(runtime) = &runtime {
            let _ = worker::run(runtime.handle(), queue, &rx, proxy);
        }
    });
    tx
}

/// Does something at the end of a thread, also when the thread crashes. Without its worker this
/// program would stay open and do nothing, and Margo would not know.
struct Last<F: Fn()>(F);

impl<F: Fn()> Drop for Last<F> {
    fn drop(&mut self) {
        (self.0)()
    }
}

async fn verify(session: login::Session, save: bool) -> std::result::Result<Verified, Unverified> {
    use ytmusic_api::ApiError;

    let client = session.client().ok_or(Unverified::Refused)?;
    let user = tokio::time::timeout(Duration::from_secs(15), client.get_account_info())
        .await
        .map_err(|_| Unverified::Offline)?
        .map_err(|e| match e {
            ApiError::Transport(_) => Unverified::Offline,
            ApiError::Http { status, .. } if status == 429 || status >= 500 => Unverified::Offline,
            _ => Unverified::Refused,
        })?;
    Ok(Verified {
        client,
        session,
        name: user.account_name,
        handle: user.channel_handle,
        save,
    })
}

#[cfg(test)]
mod playback_test {
    use super::*;
    use margo_player_engine::audio::Player;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Instant,
    };

    #[test]
    #[ignore = "requires ffmpeg and the system audio device"]
    fn native_http_audio() {
        let encoded = std::process::Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=44100:cl=stereo",
                "-t",
                "2",
                "-c:a",
                "aac",
                "-f",
                "ipod",
                "-movflags",
                "frag_keyframe+empty_moov",
                "pipe:1",
            ])
            .output()
            .unwrap();
        assert!(
            encoded.status.success(),
            "{}",
            String::from_utf8_lossy(&encoded.stderr)
        );
        let data = encoded.stdout;
        let size = data.len() as u64;
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let link = reqwest::Url::parse(&format!(
            "http://{}/silence.m4a",
            server.local_addr().unwrap()
        ))
        .unwrap();
        let endpoint = thread::spawn(move || {
            let (mut socket, _) = server.accept().unwrap();
            let mut input = [0; 1024];
            assert!(socket.read(&mut input).unwrap() > 0);
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: audio/mp4\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n").unwrap();
            for chunk in data.chunks(256) {
                socket.write_all(chunk).unwrap();
                thread::sleep(Duration::from_millis(6));
            }
        });
        let http = reqwest::blocking::Client::builder()
            .no_proxy()
            .build()
            .unwrap();
        let song = transport::Song::open(&http, link, size, "test").unwrap();
        let mut player = Player::new();
        player.volume(0.);
        player
            .play(song.decode(0).unwrap(), 0, None, false, 0)
            .unwrap();
        let sink = player.current().unwrap();
        thread::sleep(Duration::from_millis(300));
        assert!(sink.get_pos() > Duration::ZERO && !sink.empty());
        sink.pause();
        assert!(sink.is_paused());
        sink.play();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !sink.empty() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(25))
        }
        assert!(sink.empty());
        endpoint.join().unwrap();
    }
}

#[cfg(test)]
mod crash_test {
    use super::*;

    #[test]
    fn a_crash_still_closes_the_program() {
        let (tx, rx) = mpsc::channel();
        let crashed = thread::spawn(move || {
            let _last = Last(move || tx.send("quit").unwrap());
            // Without the message that a real crash prints.
            std::panic::resume_unwind(Box::new("crash"));
        });
        assert!(crashed.join().is_err());
        assert_eq!(rx.try_recv(), Ok("quit"));
    }
}
