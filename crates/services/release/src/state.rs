use super::{Channel, Fault, Kind, Load, Offer, Order, find, install, settings, trial};
use margo_version::{Version, current};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

const FILE: &str = "updates.json";
const DAY: i64 = 86_400;
const FIRST: Duration = Duration::from_secs(60);
/// How long to wait after GitHub did not answer. The network is often late when a computer starts.
const AGAIN: Duration = Duration::from_secs(3600);

#[derive(Clone, Debug)]
pub enum Step {
    Idle,
    Checking,
    Current,
    Offered(Offer),
    Loading(Offer),
    Waiting(Version),
    Failed(Fault),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    Nightly,
    Stable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    pub channel: Channel,
    pub auto: bool,
    pub checked: i64,
    pub rejected: Option<String>,
}

impl Default for Choice {
    fn default() -> Self {
        Self {
            channel: Channel::Stable,
            auto: true,
            checked: 0,
            rejected: None,
        }
    }
}

#[derive(PartialEq, Eq)]
pub enum Event {
    Changed,
    Restart,
}

pub enum Installed {
    Version(String),
    /// Whether they came from a backup, and the copy from before. Without it nothing changed.
    Settings {
        replaced: bool,
        copy: Option<String>,
    },
}

type Found = Result<(Option<Offer>, Option<Offer>), Fault>;

/// A question to GitHub that has no answer yet.
struct Question {
    answer: Receiver<Found>,
    /// When it was asked, in seconds since 1970.
    at: i64,
    /// What the page said before, when nobody asked for this check.
    before: Option<Step>,
}

pub struct State {
    pub step: Step,
    pub choice: Choice,
    pub ask: Option<Ask>,
    pub stable: Option<Offer>,
    pub blocked: Option<Offer>,
    pub failed_version: Option<String>,
    pub restore: Option<String>,
    pub kind: Kind,
    pub progress: f32,
    pub copies: Vec<settings::Copy>,
    root: Option<PathBuf>,
    program: PathBuf,
    /// Where the project lives. Without it, nothing that needs GitHub is shown.
    pub repository: Option<&'static str>,
    check: Option<Question>,
    /// When GitHub last did not answer.
    missed: Option<Instant>,
    load: Option<Load>,
    intent: Option<(bool, Option<String>)>,
    began: Instant,
    healthy: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            step: Step::Idle,
            choice: Choice::default(),
            ask: None,
            stable: None,
            blocked: None,
            failed_version: None,
            restore: None,
            kind: Kind::Source,
            progress: 0.,
            copies: Vec::new(),
            root: None,
            program: PathBuf::new(),
            repository: margo_version::repository(),
            check: None,
            missed: None,
            load: None,
            intent: None,
            began: Instant::now(),
            healthy: false,
        }
    }
}

impl State {
    pub fn open(
        root: PathBuf,
        program: PathBuf,
        repository: Option<&'static str>,
    ) -> (Self, Option<Installed>) {
        let kind = super::kind(&program, margo_version::released());
        let default = Choice {
            channel: if current().is_nightly() {
                Channel::Nightly
            } else {
                Channel::Stable
            },
            ..Choice::default()
        };
        let mut state = Self {
            choice: margo_platform::profiles::json(0, FILE).unwrap_or(default),
            copies: settings::copies(&root),
            kind,
            repository,
            program,
            root: Some(root.clone()),
            ..Self::default()
        };
        if let Some(waiting) = install::waiting(&root)
            && let Ok(version) = waiting.version.parse()
        {
            state.step = Step::Waiting(version);
        }
        let mut updated = None;
        if let Some(result) = install::take_outcome(&root) {
            if result.restored_settings {
                updated = Some(Installed::Settings {
                    replaced: result.replaced,
                    copy: result.copy,
                })
            } else if let Some(fault) = result.fault {
                if fault == Fault::TakenBack {
                    state.failed_version = Some(result.version.clone());
                    state.choice.rejected = Some(result.version);
                    state.save();
                }
                state.step = Step::Failed(fault);
            } else {
                updated = Some(Installed::Version(result.version));
            }
        }
        (state, updated)
    }

    pub fn due(&self, now: i64) -> bool {
        self.can_check()
            && self.choice.auto
            && self.idle()
            && self.missed.is_none_or(|at| at.elapsed() >= AGAIN)
            && (self.choice.checked > now || now.saturating_sub(self.choice.checked) >= DAY)
    }

    pub fn can_check(&self) -> bool {
        self.repository.is_some() && super::file_name(self.kind).is_some()
    }

    fn idle(&self) -> bool {
        !matches!(
            self.step,
            Step::Checking | Step::Loading(_) | Step::Waiting(_)
        )
    }

    /// Asks GitHub because somebody pressed a button. `retry` also offers a version again that
    /// was taken back.
    pub fn check(&mut self, now: i64, retry: bool) {
        if retry && self.idle() && self.choice.rejected.take().is_some() {
            self.save();
        }
        self.look(now, false);
    }

    fn look(&mut self, now: i64, quiet: bool) {
        let (Some(repository), Some(file)) = (self.repository, super::file_name(self.kind)) else {
            return;
        };
        if !self.idle() {
            return;
        }
        let channel = self.choice.channel;
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let found = super::ask(repository).and_then(|json| {
                let latest = find::select(&json, channel, file, Some(repository))?;
                let stable = find::select(&json, Channel::Stable, file, Some(repository))?;
                Ok((latest, stable))
            });
            let _ = send.send(found);
        });
        let before = std::mem::replace(&mut self.step, Step::Checking);
        self.check = Some(Question {
            answer: receive,
            at: now,
            before: quiet.then_some(before),
        });
    }

    pub fn auto(&mut self, enabled: bool) {
        self.choice.auto = enabled;
        self.save();
    }

    pub fn change(&mut self, channel: Channel) -> bool {
        if channel == Channel::Nightly
            && let Some(root) = &self.root
            && !current().is_nightly()
        {
            if settings::keep(root, &current().to_string(), true).is_err() {
                self.fail(Fault::ReadOnly);
                return false;
            }
            self.copies = settings::copies(root);
        }
        self.cancel();
        self.check = None;
        self.missed = None;
        self.blocked = None;
        self.choice.channel = channel;
        self.choice.checked = 0;
        self.ask = None;
        self.save();
        true
    }

    pub fn nightly_copy(&self) -> Option<&settings::Copy> {
        self.copies.iter().find(|c| c.nightly)
    }

    pub fn load(&mut self, offer: Offer, restart: bool, restore: Option<String>) {
        let Some(root) = &self.root else { return };
        if !self.idle() || trial::running(root) {
            return;
        }
        if !self.program.parent().is_some_and(install::writable) {
            self.blocked = Some(offer);
            self.fail(Fault::ReadOnly);
            return;
        }
        install::cancel(root);
        match Load::start(&offer, &root.join(install::DIR)) {
            Ok(load) => {
                self.load = Some(load);
                self.intent = Some((restart, restore));
                self.progress = 0.;
                self.step = Step::Loading(offer);
            }
            Err(fault) => self.fail(fault),
        }
    }

    pub fn cancel(&mut self) {
        self.load = None;
        self.intent = None;
        if let Some(root) = &self.root {
            install::cancel(root);
        }
        self.step = match &self.step {
            Step::Loading(offer) => Step::Offered(offer.clone()),
            _ => Step::Idle,
        };
    }

    pub fn restart_ready(&self) -> bool {
        self.root.as_deref().and_then(install::waiting).is_some()
    }

    pub fn restore_copy(&mut self, name: String) -> bool {
        let Some(root) = self.free() else {
            return false;
        };
        let Some(copy) = self.copies.iter().find(|c| c.name == name) else {
            return false;
        };
        let order = Order {
            file: None,
            installer: false,
            version: copy.version.clone(),
            restore: Some(name),
            prepared: false,
        };
        install::order(root, &order).is_ok()
    }

    /// The settings folder, when an order for its content can wait there.
    pub fn free(&self) -> Option<&Path> {
        let root = self.root.as_deref()?;
        (self.idle() && !trial::running(root)).then_some(root)
    }

    /// Lets the settings that were prepared swap in at the restart.
    pub fn swap_in(&mut self) -> bool {
        let Some(root) = self.free() else {
            return false;
        };
        let order = Order {
            file: None,
            installer: false,
            version: current().to_string(),
            restore: None,
            prepared: true,
        };
        install::order(root, &order).is_ok()
    }

    /// Forgets an order for settings that has no restart. An update that waits stays.
    pub fn stay(&self) {
        if let Some(root) = self.root.as_ref().filter(|_| self.idle()) {
            install::cancel(root)
        }
    }

    fn receive(&mut self) -> Option<Event> {
        let result = match self.check.as_ref()?.answer.try_recv() {
            Ok(found) => found,
            Err(TryRecvError::Disconnected) => Err(Fault::Unreachable),
            Err(TryRecvError::Empty) => return None,
        };
        let question = self.check.take()?;
        match (result, question.before) {
            (Ok((offer, stable)), _) => {
                self.missed = None;
                self.choice.checked = question.at;
                self.save();
                self.stable = stable;
                self.measure(offer);
            }
            (Err(_), Some(before)) => {
                self.missed = Some(Instant::now());
                self.step = before;
                margo_log::info("updates", "GitHub does not answer, trying again in an hour");
            }
            (Err(fault), None) => {
                self.missed = Some(Instant::now());
                self.fail(fault)
            }
        }
        Some(Event::Changed)
    }

    fn measure(&mut self, offer: Option<Offer>) {
        let is_rejected =
            |offer: &Offer| self.choice.rejected.as_deref() == Some(&offer.version.to_string());
        self.step = match offer {
            Some(offer) if offer.version > current() && !is_rejected(&offer) => {
                Step::Offered(offer)
            }
            _ if self.failed_version.is_some() => Step::Failed(Fault::TakenBack),
            _ => Step::Current,
        };
    }

    pub fn poll(&mut self, now: i64) -> Option<Event> {
        if self.root.is_some() && !self.healthy && self.began.elapsed() >= FIRST {
            if let Some(root) = &self.root {
                trial::healthy(root);
                self.copies = settings::copies(root);
            }
            self.healthy = true;
        }
        if self.began.elapsed() >= FIRST && self.due(now) {
            self.look(now, true);
            return Some(Event::Changed);
        }
        self.receive().or_else(|| self.download())
    }

    fn download(&mut self) -> Option<Event> {
        let load = self.load.as_mut()?;
        let progress = (load.progress() * 100.).floor() / 100.;
        let Some(result) = load.poll() else {
            if self.progress == progress {
                return None;
            }
            self.progress = progress;
            return Some(Event::Changed);
        };
        self.load = None;
        let Step::Loading(offer) = &self.step else {
            return None;
        };
        let version = offer.version;
        let (restart, restore) = self.intent.take()?;
        let root = self.root.as_deref()?;
        let result = result.and_then(|file| {
            let order = Order {
                file: Some(file),
                installer: self.kind == Kind::Installer,
                version: version.to_string(),
                restore,
                prepared: false,
            };
            install::order(root, &order).map_err(|_| Fault::ReadOnly)
        });
        match result {
            Ok(()) => {
                self.step = Step::Waiting(version);
                Some(if restart {
                    Event::Restart
                } else {
                    Event::Changed
                })
            }
            Err(fault) => {
                install::cancel(root);
                self.fail(fault);
                Some(Event::Changed)
            }
        }
    }

    pub fn available(&self) -> Option<&Version> {
        match &self.step {
            Step::Offered(offer) | Step::Loading(offer) => Some(&offer.version),
            Step::Waiting(version) => Some(version),
            _ => None,
        }
    }

    pub fn fail(&mut self, fault: Fault) {
        self.step = Step::Failed(fault);
        margo_log::warning("updates", format!("Update could not continue: {fault:?}"));
    }

    fn save(&self) {
        if self.root.is_some()
            && let Ok(bytes) = serde_json::to_vec(&self.choice)
            && margo_platform::profiles::write(0, FILE, &bytes).is_err()
        {
            margo_log::warning("updates", "Could not save update preferences");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_are_daily_and_require_a_release_and_repository() {
        let mut state = State {
            kind: Kind::Folder,
            repository: Some("https://github.com/example/margo"),
            ..State::default()
        };
        assert!(state.due(DAY));
        state.choice.checked = DAY;
        assert!(!state.due(2 * DAY - 1));
        assert!(state.due(2 * DAY));
        assert!(state.due(DAY - 1));
        state.choice.auto = false;
        assert!(!state.due(2 * DAY));
        state.choice.auto = true;
        state.repository = None;
        assert!(!state.due(2 * DAY));
        state.repository = Some("https://github.com/example/margo");
        state.kind = Kind::Source;
        assert!(!state.due(2 * DAY));
    }

    #[test]
    fn an_update_that_waits_is_left_alone() {
        use std::fs;

        let root = std::env::temp_dir().join(format!("margo-stay-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let order = Order {
            file: Some("margo.zip".into()),
            installer: false,
            version: "0.3.0".into(),
            restore: None,
            prepared: false,
        };
        install::order(&root, &order).unwrap();
        let mut state = State {
            root: Some(root.clone()),
            step: Step::Waiting("0.3.0".parse().unwrap()),
            ..State::default()
        };
        assert!(!state.swap_in() && !state.restore_copy("0.2.0".into()));
        state.stay();
        assert!(state.restart_ready());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_check_nobody_asked_for_fails_quietly() {
        let answer = |before: Option<Step>| {
            let (send, answer) = mpsc::channel();
            send.send(Err(Fault::Unreachable)).unwrap();
            let mut state = State {
                kind: Kind::Folder,
                repository: Some("https://github.com/example/margo"),
                step: Step::Checking,
                check: Some(Question {
                    answer,
                    at: DAY,
                    before,
                }),
                ..State::default()
            };
            assert!(state.receive().is_some());
            assert_eq!(state.choice.checked, 0, "GitHub said nothing");
            assert!(!state.due(DAY), "not again at once");
            state.step
        };
        assert!(matches!(answer(Some(Step::Current)), Step::Current));
        assert!(matches!(answer(None), Step::Failed(Fault::Unreachable)));
    }

    #[test]
    fn does_not_offer_the_current_version_or_retry_a_rollback_automatically() {
        let mut state = State::default();
        let mut offer = Offer {
            version: current(),
            page: String::new(),
            name: String::new(),
            url: String::new(),
            size: 1,
            sums: String::new(),
        };
        state.measure(Some(offer.clone()));
        assert!(matches!(state.step, Step::Current));
        offer.version = "999.0.0".parse().unwrap();
        state.choice.rejected = Some(offer.version.to_string());
        state.measure(Some(offer.clone()));
        assert!(matches!(state.step, Step::Current));
        state.choice.rejected = None;
        state.measure(Some(offer));
        assert!(matches!(state.step, Step::Offered(_)));
        assert!(state.change(Channel::Nightly));
        assert!(matches!(state.step, Step::Idle));
    }

    #[test]
    fn a_version_that_was_taken_back_stays_rejected_after_a_restart() {
        let place = crate::tests::Place::new();
        let root = &place.0;
        let dir = root.join(install::DIR);
        std::fs::create_dir(&dir).unwrap();
        install::note(&dir, "999.0.0", Some(Fault::TakenBack));
        let offer = Offer {
            version: "999.0.0".parse().unwrap(),
            page: String::new(),
            name: String::new(),
            url: String::new(),
            size: 1,
            sums: String::new(),
        };
        margo_platform::profiles::within(root, || {
            let open = || State::open(root.clone(), root.join("margo"), None);
            let (state, updated) = open();
            assert!(updated.is_none());
            assert!(matches!(state.step, Step::Failed(Fault::TakenBack)));
            let (mut state, _) = open();
            assert!(matches!(state.step, Step::Idle), "it is told once");
            state.measure(Some(offer.clone()));
            assert!(matches!(state.step, Step::Current));
        });
    }
}
