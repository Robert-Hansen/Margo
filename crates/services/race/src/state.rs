//! What is known about the race, and the thread that listens. The settings window and the touch
//! display share it.
use crate::{
    WHEELS,
    f1::{self, Lap, News},
    kept::Kept,
    trace::Trace,
};
use std::{
    net::{Ipv4Addr, UdpSocket},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

mod sample;

pub type Shared = Arc<Mutex<State>>;

/// Without news for this long the game rests, and after the longer one it is closed.
const PAUSED: Duration = Duration::from_secs(3);
const CLOSED: Duration = Duration::from_secs(600);
/// How long it goes on listening after the widget was seen last.
const LINGER: Duration = Duration::from_secs(4);
/// How often it looks whether it should stop, and tries again after it could not start.
const LOOK: Duration = Duration::from_millis(500);
const AGAIN: Duration = Duration::from_secs(5);
/// How much of a lap must be driven before its fuel says something.
const ENOUGH: f32 = 0.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// No game has sent anything.
    Waiting,
    /// Another program listens to the port.
    Taken,
    Driving,
    /// The game rests, or is in a menu.
    Paused,
}

/// All that is known about the race.
#[derive(Clone, Default, Debug)]
pub struct Race {
    session: u64,
    track: f32,
    /// How many laps the race has.
    pub laps: Option<u8>,
    /// Whether others drive too.
    pub others: bool,
    pub lap: Lap,
    /// In milliseconds.
    pub best: Option<u32>,
    pub speed: u16,
    pub gear: i8,
    pub revs: u16,
    pub most_revs: u16,
    pub heat: Option<[u8; WHEELS]>,
    pub wear: Option<[f32; WHEELS]>,
    /// How many laps the tyres are good for.
    pub life: Option<u8>,
    fuel: Option<f32>,
    /// The fuel and the metres driven when both were seen first.
    from: Option<(f32, f32)>,
    trace: Trace,
    /// The fastest lap that was seen as a whole.
    fastest: Option<Trace>,
}

impl Race {
    fn take(&mut self, session: u64, news: News) {
        if session != self.session {
            *self = Self {
                session,
                ..Self::default()
            }
        }
        match news {
            News::Session {
                laps,
                others,
                track,
            } => {
                self.laps = laps;
                self.others = others;
                self.track = track as f32
            }
            News::Lap(lap) => self.drive(lap),
            News::Car {
                speed,
                gear,
                revs,
                heat,
            } => {
                self.speed = speed;
                self.gear = gear;
                self.revs = revs;
                self.heat = Some(heat)
            }
            News::Status { fuel, most_revs } => {
                self.most_revs = most_revs;
                self.fuel = Some(fuel);
                let now = (fuel, self.lap.driven);
                // Somebody filled it up, or began anew.
                let again = |from: (f32, f32)| now.0 > from.0 || now.1 < from.1;
                if self.from.is_none_or(again) {
                    self.from = Some(now)
                }
            }
            News::Wear(wear) => self.wear = Some(wear),
            News::Best(took) => self.best = Some(took),
            News::Life(laps) => self.life = Some(laps),
        }
    }

    fn drive(&mut self, lap: Lap) {
        if lap.number != self.trace.lap {
            let next = lap.number == self.trace.lap.wrapping_add(1);
            let mut done = std::mem::replace(&mut self.trace, Trace::new(lap.number));
            done.took = lap.last;
            let faster = |other: &Trace| done.took < other.took;
            let counts = next && !self.lap.invalid && done.took > 0 && done.whole(self.track);
            if counts && self.fastest.as_ref().is_none_or(faster) {
                self.fastest = Some(done)
            }
        }
        if !lap.garage {
            self.trace.add(lap.at, lap.now)
        }
        self.lap = lap
    }

    /// How many milliseconds behind the fastest lap this one is. Less than zero is faster. None
    /// until there is a whole lap to compare with.
    pub fn behind(&self) -> Option<f32> {
        self.trace.behind(self.fastest.as_ref()?)
    }

    /// The lap it is compared with. None when that is the best one.
    pub fn other(&self) -> Option<u8> {
        let fastest = self.fastest.as_ref()?;
        let best = self.best.is_none_or(|best| fastest.took <= best);
        (!best).then_some(fastest.lap)
    }

    /// For how many laps the fuel is enough, at the pace since it was filled up.
    pub fn fuel(&self) -> Option<f32> {
        let (fuel, (full, start)) = (self.fuel?, self.from?);
        let driven = (self.lap.driven - start) / self.track;
        let each = (full - fuel) / driven;
        (driven.is_finite() && driven >= ENOUGH && each > 0.01).then_some(fuel / each)
    }
}

#[derive(Default)]
pub struct State {
    kept: Kept,
    /// Whether the settings of the last time were read.
    loaded: bool,
    race: Race,
    /// When the game sent something last.
    heard: Option<Instant>,
    /// When the widget was on screen last.
    seen: Option<Instant>,
    /// Whether a thread listens.
    busy: bool,
    /// When it could not listen.
    failed: Option<Instant>,
    /// Whether there is something that was not drawn yet.
    fresh: bool,
    /// Whether the widget shows the tyres instead of the lap.
    pub tyres: bool,
    /// A made-up race for a picture. Nothing replaces it.
    pub posed: bool,
}

impl State {
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    pub fn race(&self) -> &Race {
        &self.race
    }

    pub fn mode(&self) -> Mode {
        let quiet = self.heard.map(|at| at.elapsed());
        match quiet {
            _ if self.posed && self.race.session != 0 => Mode::Driving,
            Some(quiet) if quiet < PAUSED => Mode::Driving,
            _ if self.failed.is_some() => Mode::Taken,
            Some(quiet) if quiet < CLOSED => Mode::Paused,
            _ => Mode::Waiting,
        }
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
        let before = self.kept;
        change(&mut self.kept);
        if self.kept != before {
            self.kept.save()
        }
    }

    /// Whether something came since the last time somebody asked.
    pub fn tick(&mut self) -> bool {
        std::mem::take(&mut self.fresh)
    }

    fn hear(&mut self, data: &[u8]) {
        if let Some((session, news)) = f1::read(data) {
            self.race.take(session, news);
            self.heard = Some(Instant::now());
            self.fresh = true
        }
    }

    /// Whether the widget is still looked at.
    fn wanted(&self) -> bool {
        self.seen.is_some_and(|at| at.elapsed() < LINGER)
    }

    /// Whether to start listening now.
    fn starts(&mut self, seen: bool) -> bool {
        if seen {
            self.load();
            self.seen = Some(Instant::now())
        }
        let waits = self.failed.is_some_and(|at| at.elapsed() < AGAIN);
        let starts = seen && !self.busy && !waits;
        self.busy |= starts;
        starts
    }
}

/// Listens to the game while the widget is on screen, which `seen` says.
pub fn watch(shared: &Shared, seen: bool) {
    if shared.lock().unwrap().starts(seen) {
        let shared = shared.clone();
        std::thread::spawn(move || listen(&shared));
    }
}

fn open(kept: Kept) -> std::io::Result<UdpSocket> {
    // Only this computer can reach it, unless the game runs on another one.
    let from = if kept.away {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let socket = UdpSocket::bind((from, kept.port))?;
    socket.set_read_timeout(Some(LOOK))?;
    Ok(socket)
}

fn listen(shared: &Shared) {
    let place = |kept: Kept| (kept.port, kept.away);
    let kept = *shared.lock().unwrap().kept();
    let socket = open(kept);
    {
        let mut s = shared.lock().unwrap();
        s.failed = socket.is_err().then(Instant::now);
        s.fresh = true
    }
    if let Ok(socket) = socket {
        // Larger than anything the game sends.
        let mut data = [0; 2048];
        loop {
            // Nothing in time is no news. Other errors must not make it spin.
            let got = socket.recv(&mut data);
            let mut s = shared.lock().unwrap();
            if !s.wanted() || place(*s.kept()) != place(kept) {
                break;
            }
            match got {
                Ok(size) => s.hear(&data[..size]),
                Err(error) => {
                    drop(s);
                    use std::io::ErrorKind::{TimedOut, WouldBlock};
                    if !matches!(error.kind(), TimedOut | WouldBlock) {
                        std::thread::sleep(LOOK)
                    }
                }
            }
        }
    }
    shared.lock().unwrap().busy = false
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRACK: f32 = 5000.;

    fn started() -> Race {
        let mut race = Race::default();
        race.take(
            1,
            News::Session {
                laps: Some(15),
                others: true,
                track: TRACK as u16,
            },
        );
        race
    }

    /// Drives a part of a lap at this speed, in metres each second.
    fn drive(race: &mut Race, number: u8, speed: f32, to: f32, last: u32) {
        let mut at = 1.;
        while at < to {
            let lap = Lap {
                number,
                last,
                at,
                now: (at / speed * 1000.) as u32,
                driven: (number - 1) as f32 * TRACK + at,
                ..Lap::default()
            };
            race.take(1, News::Lap(lap));
            at += 20.
        }
    }

    #[test]
    fn it_compares_with_the_fastest_lap() {
        let mut race = started();
        drive(&mut race, 1, 50., TRACK, 0);
        assert_eq!(race.behind(), None);
        drive(&mut race, 2, 60., 2000., 100_000);
        assert!(race.behind().unwrap() < 0.);
        drive(&mut race, 2, 60., TRACK, 100_000);
        // Slower than the second lap, which is the fastest now.
        drive(&mut race, 3, 55., 2000., 83_333);
        assert!(race.behind().unwrap() > 0.);
        assert_eq!(race.other(), None);
        // The game knows a faster one that was not seen.
        race.take(1, News::Best(80_000));
        assert_eq!(race.other(), Some(2));
    }

    #[test]
    fn a_lap_that_does_not_count_is_no_comparison() {
        let mut race = started();
        drive(&mut race, 1, 50., TRACK, 0);
        race.lap.invalid = true;
        drive(&mut race, 2, 50., 1000., 100_000);
        assert_eq!(race.behind(), None);
        // Nor one that was seen from its middle on.
        let mut race = started();
        race.trace = Trace::new(1);
        race.trace.add(3000., 60_000);
        drive(&mut race, 2, 50., 1000., 100_000);
        assert_eq!(race.behind(), None);
    }

    #[test]
    fn another_session_begins_anew() {
        let mut race = started();
        race.take(1, News::Best(80_000));
        race.take(2, News::Life(9));
        assert_eq!((race.best, race.life, race.laps), (None, Some(9), None));
    }

    #[test]
    fn fuel_lasts_as_long_as_it_did_so_far() {
        let mut race = started();
        let status = |fuel| News::Status {
            fuel,
            most_revs: 13_000,
        };
        race.take(1, status(30.));
        assert_eq!(race.fuel(), None);
        race.lap.driven = 0.3 * TRACK;
        race.take(1, status(29.4));
        assert_eq!(race.fuel(), None);
        race.lap.driven = 2. * TRACK;
        race.take(1, status(26.));
        // Two kilograms for each lap.
        assert_eq!(race.fuel(), Some(13.));
        race.take(1, status(40.));
        assert_eq!(race.fuel(), None);
    }

    #[test]
    fn it_only_listens_while_somebody_looks() {
        let mut s = State::default();
        assert!(!s.starts(false) && !s.wanted());
        assert!(s.starts(true) && s.wanted());
        // One is enough.
        assert!(!s.starts(true));
        s.busy = false;
        s.failed = Some(Instant::now());
        assert!(!s.starts(true));
        assert_eq!(s.mode(), Mode::Taken);
    }

    #[test]
    fn it_hears_what_is_sent_to_its_port() {
        // The system chooses a free one.
        let free = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = free.local_addr().unwrap().port();
        let shared = Shared::default();
        shared.lock().unwrap().keep(|kept| kept.port = port);
        assert!(open(*shared.lock().unwrap().kept()).is_err());
        drop(free);
        watch(&shared, true);
        let mut data = [0; 926];
        data[..2].copy_from_slice(&2026u16.to_le_bytes());
        (data[6], data[7], data[32], data[35]) = (1, 5, 15, 15);
        let game = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let start = Instant::now();
        while shared.lock().unwrap().race().laps.is_none() {
            assert!(start.elapsed() < Duration::from_secs(10), "nothing heard");
            let _ = game.send_to(&data, (Ipv4Addr::LOCALHOST, port));
            std::thread::sleep(Duration::from_millis(20))
        }
        let mut s = shared.lock().unwrap();
        assert_eq!((s.mode(), s.race().laps), (Mode::Driving, Some(15)));
        assert!(s.tick() && !s.tick());
        // Nobody looks any more, so that the thread ends.
        s.seen = None;
        drop(s);
        while shared.lock().unwrap().busy {
            assert!(start.elapsed() < Duration::from_secs(20), "still listens");
            std::thread::sleep(Duration::from_millis(20))
        }
    }
}
