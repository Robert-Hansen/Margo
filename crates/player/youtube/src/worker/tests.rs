//! The worker without a window, speakers, the real login or the network.
use super::*;
use crate::{Unverified, Verified};
use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::mpsc,
};

#[derive(Clone, Default)]
struct Memory(Rc<RefCell<Option<String>>>, Rc<Cell<bool>>);

impl Keeper for Memory {
    fn load(&self) -> Result<Option<String>, ()> {
        Ok(self.0.borrow().clone())
    }

    fn save(&self, value: &str) -> Result<(), ()> {
        if self.1.get() {
            return Err(());
        }
        *self.0.borrow_mut() = Some(value.into());
        Ok(())
    }

    fn clear(&self) -> Result<(), ()> {
        *self.0.borrow_mut() = None;
        Ok(())
    }
}

struct Stage {
    worker: Worker,
    kept: Memory,
    asked: Rc<RefCell<Vec<&'static str>>>,
    told: Rc<RefCell<Vec<Value>>>,
    rx: Receiver<Message>,
    file: PathBuf,
    rt: Option<tokio::runtime::Runtime>,
}

impl Stage {
    fn new(name: &str) -> Self {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let (queue, rx) = mpsc::channel();
        let (kept, asked, told) = (Memory::default(), Rc::default(), Rc::default());
        let file = std::env::temp_dir().join(format!("deck-{name}-{}.json", std::process::id()));
        let svc = api::Service {
            session: None,
            visitor: Default::default(),
            http: reqwest::blocking::Client::new(),
            rt: rt.handle().clone(),
        };
        let (asks, tells): (Rc<RefCell<Vec<_>>>, Rc<RefCell<Vec<_>>>) =
            (Rc::clone(&asked), Rc::clone(&told));
        let worker = Worker::new(
            svc,
            queue,
            Box::new(move |request| {
                asks.borrow_mut().push(match request {
                    Request::Open => "open",
                    Request::Renew(..) => "renew",
                    Request::Forget(_) => "forget",
                    Request::Blocked(_) | Request::Quit => "other",
                })
            }),
            Box::new(move |event| {
                tells.borrow_mut().push(event);
                Ok(())
            }),
            Box::new(kept.clone()),
            resume::Resume::at(file.clone()),
        );
        Self {
            worker,
            kept,
            asked,
            told,
            rx,
            file,
            rt: Some(rt),
        }
    }

    fn command(&mut self, op: &str) {
        self.send(Message::Command(json!({"op":op})))
    }

    fn send(&mut self, message: Message) {
        self.worker.receive(message).unwrap()
    }

    /// Signs in as after the window, where the login is new.
    fn sign_in(&mut self, name: &str) {
        self.command("login");
        self.send(Message::Verified(user(name, true)));
    }

    fn told(&self) -> Vec<Value> {
        self.told.take()
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        self.rt.take().unwrap().shutdown_background();
        let _ = std::fs::remove_file(&self.file);
    }
}

fn user(name: &str, save: bool) -> Box<Verified> {
    let session = login::Session {
        cookie: "SAPISID=made-up; __Secure-3PAPISID=made-up".into(),
        page: None,
        profile: None,
    };
    Box::new(Verified {
        client: session.client().unwrap(),
        session,
        name: name.into(),
        handle: None,
        save,
    })
}

#[test]
fn one_window_opens_for_a_sign_in() {
    let mut s = Stage::new("window");
    s.command("login");
    s.command("login");
    assert_eq!(*s.asked.borrow(), ["open"]);
    // After a window that failed, there may be another.
    s.send(Message::Failure("player-no-sign-in-window"));
    s.command("login");
    assert_eq!(*s.asked.borrow(), ["open", "open"]);
    s.send(Message::Verified(user("one", true)));
    s.command("login");
    assert_eq!(s.asked.borrow().len(), 2);
}

#[test]
fn a_renewed_login_that_is_not_saved_is_told_once() {
    let mut s = Stage::new("renewed");
    s.sign_in("one");
    let old = s.kept.0.borrow().clone();
    s.told();
    s.kept.1.set(true);
    let mut renew = || {
        let epoch = s.worker.access.epoch;
        s.worker.renewed(epoch, Ok(user("one", false))).unwrap();
        s.told().len()
    };
    assert_eq!([renew(), renew()], [1, 0]);
    assert_eq!(*s.kept.0.borrow(), old);
}

#[test]
fn a_login_is_kept_until_the_user_signs_out() {
    let mut s = Stage::new("kept");
    // Nobody asked for this one.
    s.send(Message::Verified(user("stranger", true)));
    assert!(s.worker.access.account.is_none() && s.kept.0.borrow().is_none());
    s.sign_in("one");
    assert!(s.told().contains(&json!({"account":true})));
    assert!(s.kept.0.borrow().is_some() && s.worker.svc.session.is_some());
    s.command("logout");
    assert!(s.told().contains(&json!({"account":false})));
    assert!(s.kept.0.borrow().is_none() && s.worker.svc.session.is_none());
    assert_eq!(*s.asked.borrow(), ["open", "forget"]);
}

#[test]
fn answers_from_before_a_sign_out_are_ignored() {
    let mut s = Stage::new("late");
    s.sign_in("one");
    let before = s.worker.access.epoch;
    s.command("logout");
    s.told();
    s.send(Message::Renewed(before, Ok(user("one", false))));
    s.send(Message::Switched(before, Some(user("two", true))));
    s.send(Message::Event(before, json!({"channels":[]})));
    assert!(s.worker.access.account.is_none() && s.kept.0.borrow().is_none());
    assert!(s.told().is_empty() && s.rx.try_recv().is_err());
}

#[test]
fn a_renewal_belongs_to_the_same_account() {
    let mut s = Stage::new("renewal");
    s.sign_in("one");
    s.told();
    let epoch = s.worker.access.epoch;
    s.send(Message::Renewed(epoch, Ok(user("one", false))));
    // Without a connection the login may still be good.
    s.send(Message::Renewed(epoch, Err(Unverified::Offline)));
    assert!(s.told().is_empty() && !s.worker.access.expired);
    s.send(Message::Renewed(epoch, Ok(user("other", false))));
    assert!(s.worker.access.expired);
    assert_eq!(s.worker.access.account.as_ref().unwrap().name, "one");
    // The user is told once, and no window opens by itself.
    assert_eq!(s.told().len(), 1);
    s.send(Message::Lapsed);
    assert!(s.told().is_empty());
    assert_eq!(*s.asked.borrow(), ["open"]);
}

#[test]
fn another_channel_starts_without_the_old_song() {
    let mut s = Stage::new("channel");
    s.sign_in("one");
    let (epoch, song) = (s.worker.access.epoch, s.worker.generation);
    s.told();
    s.send(Message::Switched(epoch, None));
    assert_eq!(s.told(), [json!({"switched":false})]);
    s.send(Message::Switched(epoch, Some(user("two", true))));
    assert_eq!(s.told(), [json!({"switched":true})]);
    assert_eq!(s.worker.access.account.as_ref().unwrap().name, "two");
    assert!(s.worker.generation > song && s.worker.access.epoch > epoch);
}

#[test]
fn only_the_newest_sound_is_heard() {
    let mut s = Stage::new("sound");
    s.send(Message::Media(7, 0, true, Err(transport::LOST)));
    assert!(s.told().is_empty());
    s.send(Message::Media(0, 0, true, Err(transport::LOST)));
    let told = s.told();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0]["state"], "failed");
    // Without a song there is nothing to seek in, and nothing to bring to other speakers.
    s.command("output");
    s.send(Message::Command(json!({"op":"seek","at":5000})));
    assert_eq!(s.worker.current.turn.load(Relaxed), 0);
}

#[test]
fn a_song_waits_for_the_network_but_not_for_ever() {
    let mut s = Stage::new("network");
    let lost = |s: &mut Stage, reason| {
        let turn = s.worker.current.turn.load(Relaxed);
        s.send(Message::Media(turn, 7000, true, Err(reason)));
        s.told()[0]["again"] == true
    };
    let mut waits = Vec::new();
    while lost(&mut s, transport::LOST) {
        waits.push(s.worker.wait());
    }
    assert_eq!(waits.len(), 6);
    assert!(waits.is_sorted() && waits[0] <= Duration::from_secs(5));
    // Nothing waits any more.
    assert_eq!(s.worker.wait(), Duration::from_secs(60));
}

#[test]
fn only_a_lost_network_is_tried_again() {
    let mut s = Stage::new("refused");
    // The song has no name here, so nothing leaves the computer.
    s.send(Message::Command(json!({"op":"play","g":1})));
    let turn = s.worker.current.turn.load(Relaxed);
    // YouTube takes Margo for a robot. Only the person may ask again.
    s.send(Message::Media(turn, 0, true, Err(transport::PAUSED)));
    assert_eq!(s.told()[0]["again"], false);
    // What the person paused stays quiet, also when the pause comes later.
    s.send(Message::Media(turn, 0, true, Err(transport::LOST)));
    assert_eq!(s.told()[0]["again"], true);
    s.command("pause");
    assert_eq!(s.worker.wait(), Duration::from_secs(60));
    s.send(Message::Media(turn, 0, true, Err(transport::LOST)));
    assert_eq!(s.told()[0]["again"], false);
    assert_eq!(s.worker.current.turn.load(Relaxed), turn);
    // Going on asks at once.
    s.command("resume");
    assert_eq!(s.worker.current.turn.load(Relaxed), turn + 1);
}
