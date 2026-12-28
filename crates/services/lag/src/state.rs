//! What was measured, and when to measure again. The settings window and the touch display share
//! it.
use super::{
    Round, SERVER, STOPS, Way,
    judge::{Part, RECENT, Verdict, judge},
    kept::Kept,
    measure::{Path, ready},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

mod sample;

pub type Shared = Arc<Mutex<State>>;

pub const HOUR: i64 = 3600;
/// The points of the last hour.
pub const MINUTES: usize = 60;
/// How often everybody is asked, in seconds.
const EVERY: i64 = 2;
/// How often the way is looked for. Sooner after nothing came back.
const LOOK: i64 = 60;
const AGAIN: i64 = 10;
/// Older rounds say nothing about now.
const OLD: i64 = 180;

/// One minute of the last hour.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub struct Point {
    /// In milliseconds, in the middle of all answers.
    pub took: [Option<f32>; STOPS],
    /// Whether answers of the server got lost.
    pub lost: bool,
}

#[derive(Default)]
pub struct State {
    kept: Kept,
    /// Whether the settings of the last time were read.
    loaded: bool,
    path: Option<Path>,
    way: Way,
    /// When the way was looked for.
    found: i64,
    /// Those of the last hour.
    rounds: VecDeque<Round>,
    /// When everybody was asked last.
    asked: i64,
    busy: bool,
    verdict: Verdict,
    since: i64,
    /// Whether the widget shows the last hour instead of the way.
    pub hour: bool,
    /// Made-up answers for a picture. Nothing replaces them.
    pub posed: bool,
}

impl State {
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    pub fn way(&self) -> &Way {
        &self.way
    }

    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// Since when it is like this. None while there is nothing to complain about.
    pub fn since(&self) -> Option<i64> {
        use Verdict::{Fine, Helpless, Measuring};

        let calm = matches!(self.verdict, Measuring | Fine | Helpless);
        (!calm).then_some(self.since)
    }

    /// Reads what was kept, once.
    pub fn load(&mut self) {
        if !self.loaded {
            self.loaded = true;
            self.kept = Kept::load()
        }
    }

    /// Changes something that is kept.
    pub fn keep(&mut self, change: impl FnOnce(&mut Kept)) {
        self.load();
        let before = self.kept.clone();
        change(&mut self.kept);
        if self.kept == before {
            return;
        }
        if self.kept.server != before.server {
            self.forget();
            self.found = 0
        }
        self.kept.save()
    }

    /// What was measured was about another way.
    fn forget(&mut self) {
        self.rounds.clear();
        self.verdict = Verdict::Measuring
    }

    /// The rounds that say something about now.
    fn recent(&self, now: i64) -> Vec<Round> {
        let new = self.rounds.iter().rev().take(RECENT);
        let mut all: Vec<Round> = new.take_while(|r| r.at > now - OLD).copied().collect();
        all.reverse();
        all
    }

    /// How each stop did lately.
    pub fn parts(&self, now: i64) -> [Part; STOPS] {
        let recent = self.recent(now);
        std::array::from_fn(|stop| Part::new(&recent, stop))
    }

    /// The last hour, minute by minute. None where nobody looked.
    pub fn minutes(&self, now: i64) -> [Option<Point>; MINUTES] {
        let mut all: [Vec<Round>; MINUTES] = std::array::from_fn(|_| Vec::new());
        for r in &self.rounds {
            let ago = (now - r.at).max(0) as usize / 60;
            if ago < MINUTES {
                all[MINUTES - 1 - ago].push(*r)
            }
        }
        all.map(|rounds| {
            let part = |stop| Part::new(&rounds, stop);
            (!rounds.is_empty()).then(|| Point {
                took: std::array::from_fn(|stop| part(stop).took),
                lost: part(SERVER).loses().is_some(),
            })
        })
    }

    fn judge(&mut self, now: i64) {
        let verdict = judge(&self.way, &self.parts(now), self.kept.slow as f32);
        if !verdict.like(self.verdict) {
            self.since = now
        }
        self.verdict = verdict
    }

    /// Whether to ask now. `seen` says whether the widget is on screen.
    fn plan(&mut self, seen: bool, now: i64) -> Option<Job> {
        self.load();
        // A clock that was set back must not stop it for hours.
        let waits = now >= self.asked && now - self.asked < EVERY;
        if !seen || self.busy || waits {
            return None;
        }
        // Nobody looked for a while, so what was wrong then says nothing about now.
        if now - self.asked > OLD {
            self.verdict = Verdict::Measuring
        }
        let nothing = self.rounds.back().is_none_or(|r| r.took == [None; STOPS]);
        let every = if nothing { AGAIN } else { LOOK };
        let known = now >= self.found && now - self.found < every;
        let look = self.path.is_none() || !known;
        if look {
            self.found = now
        }
        self.busy = true;
        self.asked = now;
        Some(Job {
            server: self.kept.server.clone(),
            path: self.path.clone(),
            look,
        })
    }

    /// Takes over what a job brought. `now` is when it ended.
    fn take(&mut self, job: &Job, path: Path, round: Option<Round>, now: i64) {
        self.busy = false;
        // Somebody chose another server meanwhile.
        if job.server != self.kept.server {
            return;
        }
        if !self.path.as_ref().is_some_and(|p| p.like(&path)) {
            self.forget()
        }
        self.way = path.way();
        self.path = Some(path);
        self.rounds.extend(round);
        while self.rounds.front().is_some_and(|r| r.at <= now - HOUR) {
            self.rounds.pop_front();
        }
        self.judge(now)
    }
}

/// What a thread has to do.
struct Job {
    server: String,
    path: Option<Path>,
    look: bool,
}

/// Asks everybody when it is time for that. `seen` says whether the widget is on screen.
pub fn watch(shared: &Shared, seen: bool, now: i64) {
    if seen && !ready() {
        shared.lock().unwrap().verdict = Verdict::Helpless;
        return;
    }
    let job = shared.lock().unwrap().plan(seen, now);
    let Some(job) = job else {
        return;
    };
    let shared = shared.clone();
    std::thread::spawn(move || {
        let clock = || chrono::Utc::now().timestamp();
        let known = job.path.clone().filter(|_| !job.look);
        let path = known.unwrap_or_else(|| Path::find(&job.server, job.path.as_ref()));
        let round = path.way().link.map(|_| path.ask(clock()));
        shared.lock().unwrap().take(&job, path, round, clock())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bad, ROUTER};

    const NOW: i64 = 1_800_000_000;

    #[test]
    fn it_only_asks_while_somebody_looks() {
        let mut s = State::default();
        assert!(s.plan(false, NOW).is_none());
        assert!(s.plan(true, NOW).is_some_and(|job| job.look));
        // One at a time.
        assert!(s.plan(true, NOW + 9).is_none());
        s.busy = false;
        assert!(s.plan(true, NOW + 1).is_none());
        assert!(s.plan(true, NOW + 2).is_some());
        // The clock was set back.
        s.busy = false;
        assert!(s.plan(true, NOW - HOUR).is_some());
    }

    #[test]
    fn another_server_begins_anew() {
        let mut s = State::sample(NOW);
        assert!(!s.rounds.is_empty());
        s.keep(|kept| kept.slow = 50);
        assert!(!s.rounds.is_empty());
        s.keep(|kept| kept.server = "example.org".into());
        assert!(s.rounds.is_empty() && s.verdict() == Verdict::Measuring);
        // What was wrong before nobody looked is not wrong now.
        s.verdict = Verdict::Fine;
        (s.busy, s.asked) = (false, NOW);
        assert!(s.plan(true, NOW + OLD).is_some() && s.verdict() == Verdict::Fine);
        s.busy = false;
        assert!(s.plan(true, NOW + 3 * OLD).is_some() && s.verdict() == Verdict::Measuring);
    }

    #[test]
    fn the_sample_blames_the_server() {
        let s = State::sample(NOW);
        assert_eq!(s.verdict(), Verdict::Server(Bad::Lossy));
        assert!(s.since().is_some_and(|at| at < NOW && at > NOW - HOUR));
        let parts = s.parts(NOW);
        assert!(parts[ROUTER].took < parts[SERVER].took);
        assert_eq!(State::fine(NOW).since(), None);
    }

    #[test]
    fn the_hour_has_holes_where_nobody_looked() {
        let mut s = State::sample(NOW);
        assert!(s.minutes(NOW).iter().all(Option::is_some));
        s.rounds.retain(|r| r.at < NOW - 1200 || r.at > NOW - 600);
        let minutes = s.minutes(NOW);
        assert_eq!(minutes.iter().filter(|m| m.is_none()).count(), 10);
        // What was seen long ago says nothing about now.
        assert_eq!(s.parts(NOW + HOUR)[SERVER].asked, 0);
    }
}
