//! The thread that does what Margo asks. What belongs to the login is in [`account`], and what
//! belongs to the song in [`playing`].
mod account;
mod playing;
#[cfg(test)]
mod tests;

pub use playing::Prepared;

use super::{Message, Request, api, login, requests, resume, transport};
use account::Access;
use margo_player_discord::status::Discord;
use margo_player_engine::{
    audio::{self, Player},
    emit, vault,
};
use playing::Current;
use serde_json::{Value, json};
use std::{
    io,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc::{Receiver, RecvTimeoutError, Sender},
    },
    time::{Duration, Instant},
};
use tao::event_loop::EventLoopProxy;
use tokio::runtime::Handle;

/// Where the login is kept. Tests have a place of their own.
trait Keeper {
    fn load(&self) -> Result<Option<String>, ()>;
    fn save(&self, value: &str) -> Result<(), ()>;
    fn clear(&self) -> Result<(), ()>;
}

impl Keeper for vault::Vault {
    fn load(&self) -> Result<Option<String>, ()> {
        self.load()
    }

    fn save(&self, value: &str) -> Result<(), ()> {
        self.save(value)
    }

    fn clear(&self) -> Result<(), ()> {
        self.clear()
    }
}

struct Worker {
    /// Answers of slow work come back through here.
    queue: Sender<Message>,
    /// Asks the thread with the windows.
    ask: Box<dyn Fn(Request)>,
    /// Tells Margo.
    tell: Box<dyn Fn(Value) -> io::Result<()>>,
    vault: Box<dyn Keeper>,
    svc: api::Service,
    access: Access,
    player: Player,
    current: Current,
    prepared: Option<Prepared>,
    /// Counts requests for the next song, so only the newest one is kept.
    next: u64,
    /// The number Margo gave the song, which every message about it carries.
    generation: u64,
    /// When Margo was last told the position.
    tick: Instant,
    resume: resume::Resume,
    discord: Discord,
    /// Count the pages and the queues, as only the newest one still needs pictures.
    page: Arc<AtomicU64>,
    queue_art: Arc<AtomicU64>,
}

pub fn run(
    rt: &Handle,
    queue: Sender<Message>,
    rx: &Receiver<Message>,
    proxy: EventLoopProxy<Request>,
) -> io::Result<()> {
    let http = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(90))
        .redirect(transport::redirects())
        .build()
        .map_err(|_| io::Error::other("HTTP setup failed"))?;
    let svc = api::Service {
        session: None,
        visitor: Default::default(),
        http,
        rt: rt.clone(),
    };
    let mut worker = Worker::new(
        svc,
        queue,
        Box::new(move |request| {
            let _ = proxy.send_event(request);
        }),
        Box::new(emit),
        Box::new(vault::Vault(vault::SERVICE)),
        resume::Resume::new(),
    );
    let output = worker.queue.clone();
    audio::watch(worker.player.lost.clone(), move || {
        output
            .send(Message::Command(json!({"op":"output"})))
            .is_ok()
    });
    worker.sign_in_again()?;
    loop {
        match rx.recv_timeout(worker.wait()) {
            Ok(Message::Exit) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
            Ok(message) => worker.receive(message)?,
        }
        worker.check_login();
        worker.follow()?;
    }
    worker.resume.save();
    Ok(())
}

impl Worker {
    fn new(
        svc: api::Service,
        queue: Sender<Message>,
        ask: Box<dyn Fn(Request)>,
        tell: Box<dyn Fn(Value) -> io::Result<()>>,
        vault: Box<dyn Keeper>,
        resume: resume::Resume,
    ) -> Self {
        Self {
            queue,
            ask,
            tell,
            vault,
            svc,
            access: Access::new(),
            player: Player::new(),
            current: Current::default(),
            prepared: None,
            next: 0,
            generation: 0,
            tick: Instant::now(),
            resume,
            discord: Discord::new(),
            page: Arc::default(),
            queue_art: Arc::default(),
        }
    }

    fn tell(&self, event: Value) -> io::Result<()> {
        (self.tell)(event)
    }

    fn notice(&self, text: &str) -> io::Result<()> {
        self.tell(json!({"notice":text}))
    }

    /// How long to wait for a message. A song that plays has something to tell in between.
    fn wait(&self) -> Duration {
        if self.player.current().is_none_or(|s| s.is_paused()) {
            Duration::from_secs(60)
        } else if self.player.controls.spectrum_on() {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(100)
        }
    }

    fn receive(&mut self, message: Message) -> io::Result<()> {
        match message {
            Message::Command(m) => self.command(m),
            Message::Event(epoch, v) if epoch == self.access.epoch => self.tell(v),
            Message::Failure(reason) => self.failed(reason),
            Message::Restored(result) => self.restored(result),
            Message::Verify(session, output) => {
                self.verify(session, output);
                Ok(())
            }
            Message::Lapsed => self.lapsed(),
            Message::Renewed(epoch, result) => self.renewed(epoch, result),
            Message::Verified(user) => self.verified(*user),
            Message::Switched(epoch, user) => self.switched(epoch, user),
            Message::Prepared(n, song) => {
                if n == self.next {
                    self.prepared = Some(song)
                }
                Ok(())
            }
            Message::Media(turn, at, first, result) => self.media(turn, at, first, result),
            Message::Event(..) | Message::Exit => Ok(()),
        }
    }

    fn command(&mut self, m: Value) -> io::Result<()> {
        match m["op"].as_str().unwrap_or_default() {
            "login" => self.log_in(),
            "logout" => return self.log_out(),
            "channels" => self.channels(),
            "switch_channel" => self.switch_channel(&m),
            "presence" => self.discord.update(&m),
            "remember" => self.resume.remember(m),
            "preferences" => self.player.controls.preferences(&m),
            "duck" => self.player.duck(m["value"].as_f64().unwrap_or(1.) as f32),
            "history" => {
                let service = self.svc.clone();
                self.svc
                    .rt
                    .spawn_blocking(move || service.listened(m["id"].as_str().unwrap_or_default()));
            }
            "prepare" => self.prepare(&m),
            "spectrum" => self.player.controls.set_spectrum(m["enabled"] == true),
            "play" => self.play(m),
            "pause" => self.pause(true),
            "resume" => self.pause(false),
            "output" => self.output(),
            "volume" => {
                if let Some(level) = m["value"].as_f64() {
                    self.player.volume(level as f32);
                    self.resume.volume(level);
                }
            }
            "seek" => {
                if let Some(ms) = m["at"].as_u64() {
                    self.seek(ms)
                }
            }
            "stop" => self.stop(),
            _ => self.request(m),
        }
        Ok(())
    }

    fn request(&self, m: Value) {
        let art = m["op"] == "queue_art";
        let newest = if art { &self.queue_art } else { &self.page }.clone();
        let mut turn = 0;
        if art || m.get("request").is_some() {
            turn = newest.fetch_add(1, Relaxed) + 1;
        }
        let (output, service, epoch) = (self.queue.clone(), self.svc.clone(), self.access.epoch);
        self.svc.rt.spawn_blocking(move || {
            let wanted = || turn == 0 || newest.load(Relaxed) == turn;
            requests::answer(&service, &m, &wanted, &|v| {
                output.send(Message::Event(epoch, v)).is_ok()
            })
        });
    }
}
