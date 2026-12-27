//! One attempt to set a service up. Nothing is added or saved until the service has answered.
use super::links::{Hub, LIGHTS, OBS, remember};
use super::used::Service;
use super::*;
use serde_json::{Value, json};
use std::sync::mpsc::{Receiver, TryRecvError};

/// How long an old state of Discord may still be told.
const STALE: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fault {
    Address,
    Password,
    Token,
    /// The service does not answer.
    Lost,
    NoBridge,
    /// The button of the bridge was not pressed in time, or the code was not entered.
    Late,
    /// Discord is closed.
    Closed,
    Denied,
    /// The overlay is off, and only it can ask.
    Overlay,
    Link,
    /// The link works, but leads to something else.
    NotCalendar,
    /// A part of Margo is missing.
    Part,
    /// This build has no client id for Twitch.
    App,
    /// The console has no interface for others yet.
    Old,
    Save,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    Trying,
    PressButton,
    /// The person allows it in the other program, or signs in on the display.
    Authorize,
    Failed(Fault),
}

/// What the person entered.
#[derive(Default)]
pub struct Fields {
    pub address: String,
    pub secret: String,
}

pub struct Attempt {
    pub service: Service,
    pub step: Step,
    /// The helper program names it in its answers, so that older ones do not count.
    number: u64,
    address: String,
    began: Instant,
    /// When Discord was last asked, and whether it showed its question.
    asked: Instant,
    shown: bool,
    /// Tells whether the calendar can be read.
    check: Option<Receiver<Result<(), Fault>>>,
}

/// What the Connections page shows.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum View {
    #[default]
    List,
    Setup(Service),
}

/// What went wrong with the lights, from the name of the text that the helper sent.
fn fault(why: &str) -> Fault {
    match why.trim_start_matches("player-lights-") {
        "address" | "address-start" | "address-check" | "address-secure" => Fault::Address,
        "no-bridge" => Fault::NoBridge,
        "too-late" => Fault::Late,
        "enter-token" | "token-refused" | "removed" => Fault::Token,
        _ => Fault::Lost,
    }
}

impl Hub {
    pub fn attempt(&mut self, service: Service, fields: Fields) -> Result<(), Fault> {
        let address = fields.address.trim().to_owned();
        let secret = fields.secret.trim().to_owned();
        let web = ["http://", "https://"]
            .iter()
            .any(|p| address.starts_with(p));
        match service {
            Service::Obs | Service::Calendar if address.is_empty() => return Err(Fault::Address),
            Service::Home if !web => return Err(Fault::Address),
            Service::Home if secret.is_empty() && !self.used.has(service) => {
                return Err(Fault::Token);
            }
            Service::Unifi if address.is_empty() => return Err(Fault::Address),
            Service::Unifi if secret.is_empty() && !self.used.has(service) => {
                return Err(Fault::Token);
            }
            Service::Twitch if twitch::app().is_none() => return Err(Fault::App),
            _ => {}
        }
        self.cancel();
        if service.helped() && !self.start() {
            return Err(Fault::Part);
        }
        self.attempts += 1;
        let (number, now) = (self.attempts, Instant::now());
        // An empty field means the password that is saved.
        let saved = secret.is_empty();
        match service {
            Service::Obs => {
                self.studio = Default::default();
                self.open[0] = true;
                let given = (!saved).then_some(secret);
                self.send(json!({
                    "to":"obs", "op":"connect", "try":number,
                    "host":address, "password":given, "saved":saved,
                }))
            }
            Service::Hue | Service::Home => {
                self.lamps = Default::default();
                self.open[1] = true;
                self.send(json!({
                    "to":"lights", "op":"connect", "try":number, "hue":service == Service::Hue,
                    "host":address, "token":secret, "saved":saved,
                }))
            }
            Service::Discord => {
                self.discord = "";
                self.ask_discord = true
            }
            Service::Twitch => self.enter_twitch(number),
            Service::Unifi => self.enter_unifi(number, &address, &secret),
            Service::Calendar | Service::Music => {}
        }
        self.attempt = Some(Attempt {
            service,
            step: if service == Service::Music {
                Step::Authorize
            } else {
                Step::Trying
            },
            number,
            address,
            began: now,
            asked: now,
            shown: false,
            check: None,
        });
        Ok(())
    }

    /// A calendar is read elsewhere, and the answer comes here.
    pub fn await_calendar(&mut self, check: Receiver<Result<(), Fault>>) {
        if let Some(a) = &mut self.attempt {
            a.check = Some(check)
        }
    }

    fn going(&mut self) -> Option<&mut Attempt> {
        let a = self.attempt.as_mut()?;
        (!matches!(a.step, Step::Failed(_))).then_some(a)
    }

    /// The service of an attempt that still goes on.
    pub fn trying(&self) -> Option<Service> {
        let a = self.attempt.as_ref()?;
        (!matches!(a.step, Step::Failed(_))).then_some(a.service)
    }

    /// Ends an attempt. What worked before goes on.
    pub fn cancel(&mut self) {
        let service = self.trying();
        self.attempt = None;
        if let Some(service) = service {
            self.restore(service)
        }
    }

    /// Nobody looks at the page any more.
    pub fn leave(&mut self) {
        self.cancel();
        self.view = View::List
    }

    pub fn fail(&mut self, why: Fault) {
        if let Some(a) = self.going() {
            a.step = Step::Failed(why);
            let service = a.service;
            self.restore(service)
        }
    }

    fn restore(&mut self, service: Service) {
        match service {
            Service::Obs => {
                self.studio = Default::default();
                self.open[0] = self.used.on(service) && !self.host.is_empty();
                let op = if self.open[0] { "connect" } else { "close" };
                self.send(json!({"to":"obs","op":op,"host":self.host,"saved":true}))
            }
            Service::Hue | Service::Home => {
                self.lamps = Default::default();
                self.open[1] = self.used.lights_on();
                let op = if self.open[1] { "open" } else { "close" };
                self.send(json!({"to":"lights","op":op}))
            }
            Service::Twitch => self.leave_twitch("close"),
            Service::Unifi => self.leave_unifi("close"),
            Service::Discord => self.ask_discord = false,
            Service::Calendar | Service::Music => {}
        }
    }

    fn succeed(&mut self) {
        let Some(a) = &self.attempt else { return };
        let (service, address) = (a.service, a.address.clone());
        let kept = match service {
            Service::Obs => remember("obs", address.as_str()),
            Service::Calendar => remember("calendar", address.as_str()),
            _ => true,
        };
        if !(kept && self.used.add(service)) {
            self.fail(Fault::Save);
            return;
        }
        match service {
            Service::Obs => {
                self.host = address;
                self.send(json!({"to":"obs","op":"keep"}))
            }
            Service::Hue | Service::Home => self.send(json!({"to":"lights","op":"keep"})),
            Service::Unifi => self.to_unifi(json!({"op":"keep"})),
            Service::Calendar => self.calendar = address,
            _ => {}
        }
        self.attempt = None;
        self.view = View::List
    }

    /// What an answer of the helper program means for the attempt it belongs to.
    pub(crate) fn follow(&mut self, v: &Value) {
        let Some(a) = self.going().filter(|a| v["try"] == a.number) else {
            return;
        };
        let part = match a.service {
            Service::Obs => &v["obs"],
            Service::Hue | Service::Home => &v["lights"],
            Service::Twitch => &v["twitch"],
            Service::Unifi => &v["unifi"],
            _ => return,
        };
        match part["state"].as_str() {
            Some("ready") => self.succeed(),
            Some("press") => a.step = Step::PressButton,
            Some("code") => a.step = Step::Authorize,
            Some("denied" | "expired") => self.fail(Fault::Denied),
            Some("late") => self.fail(Fault::Late),
            Some("address") => self.fail(Fault::Address),
            Some("refused") => self.fail(Fault::Token),
            Some("old") => self.fail(Fault::Old),
            Some("search") => a.step = Step::Trying,
            Some("password") => self.fail(Fault::Password),
            Some("closed") => self.fail(Fault::Lost),
            Some("setup" | "lost" | "stopped") => {
                self.fail(fault(part["why"].as_str().unwrap_or_default()))
            }
            _ => {}
        }
    }

    /// Discord, a calendar and Music answer elsewhere, so look how far they are.
    pub(crate) fn look(&mut self) {
        let (discord, music) = (self.discord, self.music);
        let Some(a) = self.going() else { return };
        match a.service {
            Service::Music if music == Some(true) => self.succeed(),
            Service::Calendar => match a.check.as_ref().map(Receiver::try_recv) {
                Some(Ok(Ok(()))) => self.succeed(),
                Some(Ok(Err(why))) => self.fail(why),
                Some(Err(TryRecvError::Disconnected)) => self.fail(Fault::Lost),
                _ => {}
            },
            Service::Discord => match discord {
                "ready" => self.succeed(),
                "asking" => {
                    a.shown = true;
                    a.step = Step::Authorize
                }
                "connect" if a.shown => self.fail(Fault::Denied),
                // It hears the question only once it was found.
                "connect" if a.asked.elapsed() > Duration::from_secs(2) => {
                    a.asked = Instant::now();
                    self.ask_discord = true
                }
                "closed" | "stopped" if a.began.elapsed() > STALE => self.fail(Fault::Closed),
                "broken" if a.began.elapsed() > STALE => self.fail(Fault::Part),
                _ => {}
            },
            _ => {}
        }
    }

    /// Forgets a service, with its address, password and sign-in. False if that was not saved.
    pub fn remove(&mut self, service: Service) -> bool {
        self.cancel();
        let kept = match service {
            Service::Obs => remember("obs", ""),
            Service::Calendar => remember("calendar", ""),
            _ => true,
        };
        if !(kept && self.used.remove(service)) {
            return false;
        }
        match service {
            Service::Obs => {
                self.start();
                self.host.clear();
                self.studio = Default::default();
                self.open[0] = false;
                self.send(json!({"to":"obs","op":"forget"}))
            }
            Service::Hue | Service::Home => {
                self.start();
                self.lamps = Default::default();
                self.open[1] = false;
                self.send(json!({"to":"lights","op":"forget"}))
            }
            Service::Twitch => {
                self.start();
                self.leave_twitch("forget")
            }
            Service::Unifi => {
                self.start();
                self.forget_unifi()
            }
            Service::Discord => self.forget_discord = true,
            Service::Calendar => self.calendar.clear(),
            Service::Music => self.forget_music = true,
        }
        self.leaving.push((service, Instant::now()));
        self.view = View::List;
        true
    }

    /// The helper program needs a moment to forget what was removed.
    pub fn leaves(&self, which: impl Fn(Service) -> bool) -> bool {
        let mut all = self.leaving.iter();
        all.any(|(s, at)| which(*s) && at.elapsed() < Duration::from_secs(5))
    }

    /// Whoever signs in to Music on the display uses it from then on.
    pub fn heard_music(&mut self, now: Option<bool>) {
        if now == Some(true) && self.music != now && self.loaded {
            self.used.add(Service::Music);
        }
        self.music = now
    }

    /// Look once more for a service that was given up.
    pub fn retry(&mut self, service: Service) {
        match service {
            Service::Obs => self.again(OBS),
            Service::Hue | Service::Home => self.again(LIGHTS),
            Service::Twitch => self.again(kinds::TWITCH_LIVE),
            Service::Unifi => self.again(kinds::UNIFI_INTERNET),
            Service::Discord => self.ask_discord = true,
            Service::Calendar | Service::Music => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Service::*;
    use super::*;
    use crate::links::tests::LOG;

    fn enter(address: &str, secret: &str) -> Fields {
        Fields {
            address: address.into(),
            secret: secret.into(),
        }
    }

    fn step(hub: &Hub) -> Step {
        hub.attempt.as_ref().unwrap().step
    }

    fn answer(hub: &mut Hub, mut v: Value) {
        v["try"] = json!(hub.attempts);
        hub.receive(&v)
    }

    /// Somebody who uses OBS already.
    fn with_obs() -> Hub {
        let mut hub = Hub {
            host: "a:1".into(),
            ..Default::default()
        };
        hub.used.add(Obs);
        hub
    }

    #[test]
    fn empty_fields_contact_nobody() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        for (service, address, secret, why) in [
            (Obs, " ", "x", Fault::Address),
            (Calendar, "", "", Fault::Address),
            (Home, "homeassistant.local", "x", Fault::Address),
            (Home, "http://home:8123", " ", Fault::Token),
        ] {
            assert_eq!(hub.attempt(service, enter(address, secret)), Err(why));
        }
        assert!(hub.attempt.is_none() && hub.busy.is_none() && hub.open == [false; 2]);
    }

    #[test]
    fn a_wrong_password_adds_nothing() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Obs, enter("a:1", "wrong")).unwrap();
        answer(&mut hub, json!({"obs":{"state":"password"}}));
        assert_eq!(step(&hub), Step::Failed(Fault::Password));
        assert!(!hub.used.has(Obs) && hub.host.is_empty() && !hub.open[0]);
    }

    #[test]
    fn a_working_connection_survives_a_bad_change() {
        let _turn = LOG.lock();
        let mut hub = with_obs();
        hub.attempt(Obs, enter("b:1", "x")).unwrap();
        answer(&mut hub, json!({"obs":{"state":"closed"}}));
        assert_eq!(step(&hub), Step::Failed(Fault::Lost));
        // The old one connects again, and that is no success of the new one.
        assert!(hub.open[0]);
        hub.receive(&json!({"obs":{"state":"ready"},"try":0}));
        assert_eq!(step(&hub), Step::Failed(Fault::Lost));
        hub.cancel();
        assert!(hub.host == "a:1" && hub.used.on(Obs) && hub.studio.state == "ready");
    }

    #[test]
    fn an_answer_from_before_does_not_count() {
        let _turn = LOG.lock();
        let mut hub = with_obs();
        hub.attempt(Obs, enter("b:1", "x")).unwrap();
        hub.receive(&json!({"obs":{"state":"ready"},"try":0}));
        assert_eq!((step(&hub), hub.host.as_str()), (Step::Trying, "a:1"));
    }

    #[test]
    fn success_adds_and_saves() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            view: View::Setup(Obs),
            ..Default::default()
        };
        hub.attempt(Obs, enter(" a:1 ", "")).unwrap();
        answer(&mut hub, json!({"obs":{"state":"ready"}}));
        assert!(hub.used.on(Obs) && hub.attempt.is_none() && hub.host == "a:1");
        assert_eq!(hub.view, View::List);
    }

    #[test]
    fn leaving_ends_it() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            view: View::Setup(Obs),
            ..Default::default()
        };
        hub.attempt(Obs, enter("a:1", "x")).unwrap();
        hub.leave();
        answer(&mut hub, json!({"obs":{"state":"ready"}}));
        assert!(hub.attempt.is_none() && !hub.used.has(Obs) && hub.view == View::List);
    }

    #[test]
    fn the_bridge_asks_for_its_button() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Hue, enter("", "")).unwrap();
        answer(&mut hub, json!({"lights":{"state":"press"}}));
        assert_eq!(step(&hub), Step::PressButton);
        let late = json!({"lights":{"state":"setup","why":"player-lights-too-late"}});
        answer(&mut hub, late);
        assert_eq!(step(&hub), Step::Failed(Fault::Late));
    }

    #[test]
    fn home_assistant_takes_the_place_of_hue() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.used.add(Hue);
        hub.attempt(Home, enter("http://home:8123", "x")).unwrap();
        let refused = json!({"lights":{"state":"setup","why":"player-lights-token-refused"}});
        answer(&mut hub, refused);
        assert_eq!(step(&hub), Step::Failed(Fault::Token));
        assert!(hub.used.on(Hue) && !hub.used.has(Home));
        hub.attempt(Home, enter("http://home:8123", "y")).unwrap();
        answer(&mut hub, json!({"lights":{"state":"ready","hue":false}}));
        assert!(hub.used.on(Home) && !hub.used.has(Hue));
    }

    #[test]
    fn every_reason_has_a_fault() {
        let _turn = LOG.lock();
        for (why, expected) in [
            ("address", Fault::Address),
            ("address-start", Fault::Address),
            ("address-check", Fault::Address),
            ("address-secure", Fault::Address),
            ("unreachable", Fault::Lost),
            ("unreadable", Fault::Lost),
            ("bridge-unreachable", Fault::Lost),
            ("too-late", Fault::Late),
            ("no-bridge", Fault::NoBridge),
            ("enter-token", Fault::Token),
            ("token-refused", Fault::Token),
        ] {
            assert_eq!(fault(&format!("player-lights-{why}")), expected, "{why}");
        }
    }

    #[test]
    fn discord_asks_first() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Discord, Fields::default()).unwrap();
        assert!(std::mem::take(&mut hub.ask_discord));
        // The display still tells what was before, for a moment.
        hub.discord = "stopped";
        hub.look();
        assert_eq!(step(&hub), Step::Trying);
        hub.discord = "asking";
        hub.look();
        assert_eq!(step(&hub), Step::Authorize);
        hub.discord = "connect";
        hub.look();
        assert_eq!(step(&hub), Step::Failed(Fault::Denied));
        hub.attempt(Discord, Fields::default()).unwrap();
        hub.discord = "ready";
        hub.look();
        assert!(hub.used.on(Discord));
    }

    #[test]
    fn a_calendar_has_to_be_read_first() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        let mut try_with = |answer: Result<(), Fault>| {
            let (tx, rx) = std::sync::mpsc::channel();
            hub.attempt(Calendar, enter("https://a.com/x", "")).unwrap();
            hub.await_calendar(rx);
            hub.look();
            assert_eq!(step(&hub), Step::Trying);
            tx.send(answer).unwrap();
            hub.look();
            (hub.used.on(Calendar), hub.calendar.clone())
        };
        assert_eq!(try_with(Err(Fault::NotCalendar)), (false, String::new()));
        assert_eq!(try_with(Ok(())), (true, "https://a.com/x".into()));
    }

    #[test]
    fn removing_forgets_everything() {
        let _turn = LOG.lock();
        let mut hub = with_obs();
        assert!(hub.remove(Obs));
        assert!(!hub.used.has(Obs) && hub.host.is_empty() && hub.leaves(|s| s == Obs));
        assert_eq!(hub.orders, [json!({"to":"obs","op":"forget"})]);
        hub.used.add(Hue);
        hub.remove(Hue);
        assert_eq!(hub.orders[1], json!({"to":"lights","op":"forget"}));
    }

    #[test]
    fn a_new_password_is_kept_only_after_success() {
        let _turn = LOG.lock();
        for (service, name, good, bad) in [
            (Obs, "obs", "ready", "password"),
            (Home, "lights", "ready", "setup"),
        ] {
            let keep = json!({"to":name,"op":"keep"});
            let mut hub = Hub::default();
            hub.attempt(service, enter("http://home:8123", "x"))
                .unwrap();
            answer(&mut hub, json!({name:{"state":bad}}));
            assert!(!hub.orders.contains(&keep), "{service:?}");
            hub.attempt(service, enter("http://home:8123", "y"))
                .unwrap();
            answer(&mut hub, json!({name:{"state":good}}));
            assert_eq!(hub.orders.last(), Some(&keep), "{service:?}");
        }
    }

    #[test]
    fn signing_in_on_the_display_adds_music_once() {
        let _turn = LOG.lock();
        let mut hub = Hub {
            loaded: true,
            ..Default::default()
        };
        hub.heard_music(Some(true));
        assert!(hub.used.has(Music));
        // Signing out takes a moment.
        hub.remove(Music);
        hub.heard_music(Some(true));
        assert!(!hub.used.has(Music) && hub.forget_music);
    }

    #[test]
    fn the_helper_ending_ends_the_attempt() {
        let _turn = LOG.lock();
        let mut hub = Hub::default();
        hub.attempt(Obs, enter("a:1", "x")).unwrap();
        hub.receive(&Value::Null);
        assert_eq!(step(&hub), Step::Failed(Fault::Part));
    }
}
