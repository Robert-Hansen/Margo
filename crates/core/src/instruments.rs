use super::*;
use chrono::Datelike;
use std::collections::{HashMap, VecDeque};

#[derive(Default, Clone)]
pub struct History {
    pub motion: charts::motion::Motion,
    pub samples: VecDeque<[Option<f32>; 3]>,
    pub cores: Vec<f32>,
    pub sensors: charts::panel::History,
    pub traffic: VecDeque<Option<[f32; 2]>>,
    pub temperatures: VecDeque<Option<f32>>,
}

impl History {
    pub fn sample(s: &mut Deck) {
        let reading = [3, 2, 1].map(|i| dashboard::reading(s, i));
        let h = &mut s.activity;
        if h.samples.len() >= 60 {
            h.samples.pop_front();
        }
        h.samples.push_back(reading);
        if h.traffic.len() >= 60 {
            h.traffic.pop_front();
        }
        h.traffic
            .push_back(s.data.rates.map(|r| r.map(|v| v as f32)));
        if h.temperatures.len() >= 60 {
            h.temperatures.pop_front();
        }
        h.temperatures.push_back(s.data.gpu[0]);
        h.cores.clear();
        h.cores
            .extend(s.sys.cpus().iter().map(sysinfo::Cpu::cpu_usage));
        let readings = devices::catalogue(s);
        s.activity.sensors.push(readings);
    }
}

#[derive(Default, Clone)]
pub struct Session {
    pub scores: [u16; 2],
    pub glasses: u8,
    pub day: i32,
    pub tempo: Option<f32>,
    pub number: i32,
    pub taps: VecDeque<Instant>,
    /// When the countdown is over, in milliseconds since 1970. This also counts while the
    /// computer sleeps, which `Instant` only does on Windows.
    pub until: Option<i64>,
    /// When somebody only touched what has to be held.
    pub hint: Option<Instant>,
    /// How many months a calendar was turned, and when.
    pub month: Option<(i32, Instant)>,
}

/// A calendar goes back to today when nobody touched it for this long.
const TURNED: Duration = Duration::from_mins(1);

impl Session {
    /// The months a calendar was turned away from this one.
    pub fn months(&self) -> i32 {
        let turned = self.month.filter(|(_, at)| at.elapsed() < TURNED);
        turned.map_or(0, |(by, _)| by)
    }

    /// Seconds that are left of a countdown this long.
    pub fn left(&self, seconds: u32, now: i64) -> u32 {
        let left = |until: i64| ((until - now).max(0) as u64).div_ceil(1000);
        // The clock may have been put back meanwhile.
        self.until
            .map_or(seconds, |until| left(until).min(seconds.into()) as u32)
    }

    /// Starts a countdown, also after one that is over, or ends the one that goes on.
    pub fn count_down(&mut self, seconds: u32, now: i64) {
        self.until = match self.until {
            Some(at) if at > now => None,
            _ => Some(now + i64::from(seconds) * 1000),
        }
    }

    pub fn beat(&mut self, now: Instant) {
        if self
            .taps
            .back()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(3))
        {
            self.taps.clear()
        }
        if self.taps.len() == 9 {
            self.taps.pop_front();
        }
        self.taps.push_back(now);
    }

    pub fn bpm(&self, window: usize) -> Option<f32> {
        let beats = self.taps.len().saturating_sub(1).min(window);
        let last = *self.taps.back()?;
        let elapsed = last
            .duration_since(self.taps[self.taps.len() - 1 - beats])
            .as_secs_f32();
        (elapsed > 0.).then_some(60. * beats as f32 / elapsed)
    }
}

#[derive(Default, Clone)]
pub struct Sessions(pub std::sync::Arc<std::sync::Mutex<HashMap<u64, Session>>>);
pub type SavedValue = ([u16; 2], u8, i32, Option<f32>, Option<i64>, i32);
pub type Snapshot = (
    HashMap<u64, SavedValue>,
    // These two are always empty. All focus timers and all coins shared them once, and older
    // files cannot be read without them.
    Option<i64>,
    Option<bool>,
    u64,
    Option<i64>,
);
pub const FILE: &str = "widget-values.json";
/// No countdown takes more than 50 minutes.
const LONGEST: i64 = 3_000_000;

pub fn snapshot(s: &Deck) -> Snapshot {
    let now = Instant::now();
    let stamp = Local::now().timestamp_millis();
    let values = s
        .sessions
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(&id, v)| (id, (v.scores, v.glasses, v.day, v.tempo, v.until, v.number)))
        .collect();
    (
        values,
        None,
        None,
        s.tools.elapsed.as_millis() as u64,
        s.tools
            .running
            .map(|start| stamp - now.saturating_duration_since(start).as_millis() as i64),
    )
}

pub fn restore(s: &mut Deck, saved: Snapshot) {
    let (values, _, _, elapsed, start) = saved;
    let now = Instant::now();
    let stamp = Local::now().timestamp_millis();
    s.tools.elapsed = Duration::from_millis(elapsed.min(1_000_000_000_000));
    if let Some(t) = start {
        s.tools.elapsed +=
            Duration::from_millis(stamp.saturating_sub(t).clamp(0, 1_000_000_000_000) as u64);
        s.tools.running = Some(now);
    }
    let mut sessions = s.sessions.0.lock().unwrap();
    for r in s.layouts.iter().flatten() {
        if let Some(&(scores, glasses, day, tempo, until, number)) = values.get(&r.id) {
            sessions.insert(
                r.id,
                Session {
                    scores: scores.map(|x| x.min(999)),
                    glasses: glasses.min(99),
                    day,
                    tempo,
                    until: until.map(|at| at.clamp(0, stamp + LONGEST)),
                    number: number.clamp(-9999, 9999),
                    ..Default::default()
                },
            );
        }
    }
}

pub fn load(s: &mut Deck) {
    if profiles::stored()
        && let Some(saved) = profiles::json(s.profile, FILE)
    {
        restore(s, saved);
        rollover(s);
    }
}

pub fn remember(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    if !profiles::stored() {
        return;
    }

    let result = serde_json::to_vec(&snapshot(s))
        .map_err(std::io::Error::other)
        .and_then(|bytes| profiles::write(s.profile, FILE, &bytes));
    if result.is_err() {
        s.status = t!("editor-values-not-saved").into();
        if let Some(c) = &s.controller {
            c.update(|d, _| d.status = t!("editor-values-not-saved").into())
        }
    }
}

pub fn today() -> i32 {
    Local::now().date_naive().num_days_from_ce()
}

impl Session {
    pub fn reset_if_due(&mut self, day: i32) -> bool {
        if self.day == day {
            return false;
        }
        self.day = day;
        self.glasses = 0;
        true
    }
}

/// How long the computer slept between two looks at the clocks. On Linux and macOS, `Instant`
/// stands still meanwhile.
fn slept(ran: Duration, passed: i64) -> Duration {
    let gap = passed - ran.as_millis() as i64;
    // Less is only a clock that was set right.
    Duration::from_millis(if gap < 10_000 { 0 } else { gap as u64 })
}

/// Lets the stopwatch go on over a sleep of the computer.
fn catch_up(s: &mut Deck) {
    static LAST: std::sync::Mutex<Option<(Instant, i64)>> = std::sync::Mutex::new(None);
    let now = (Instant::now(), Local::now().timestamp_millis());
    let last = LAST.lock().unwrap().replace(now);
    let Some((at, stamp)) = last.filter(|_| s.tools.running.is_some() && !cfg!(windows)) else {
        return;
    };
    let gap = slept(now.0 - at, now.1 - stamp);
    if gap.is_zero() {
        return;
    }
    s.tools.elapsed += gap;
    if let Some(o) = &s.output {
        o.update(move |d, _| d.tools.elapsed += gap)
    }
}

/// Runs once a second on the controller.
pub fn rollover(s: &mut Deck) {
    catch_up(s);
    let day = today();
    let mut changed = false;
    {
        let mut values = s.sessions.0.lock().unwrap();
        for r in s
            .layouts
            .iter()
            .flatten()
            .filter(|r| r.kind == kinds::WATER && drinks::is_daily(r.mode))
        {
            if let Some(v) = values.get_mut(&r.id) {
                changed |= v.reset_if_due(day)
            }
        }
    }
    if changed {
        remember(s)
    }
}

impl Sessions {
    pub fn number(&self, id: u64) -> i32 {
        self.0.lock().unwrap().get(&id).map_or(0, |v| v.number)
    }

    /// Tells for some seconds that the button has to be held.
    pub fn hint(&self, id: u64) {
        self.0.lock().unwrap().entry(id).or_default().hint = Some(Instant::now())
    }

    pub fn hinted(&self, id: u64) -> bool {
        let at = self.0.lock().unwrap().get(&id).and_then(|v| v.hint);
        at.is_some_and(|at| at.elapsed() < Duration::from_secs(4))
    }

    pub fn set_number(s: &mut Deck, id: u64, value: i32) {
        s.sessions.0.lock().unwrap().entry(id).or_default().number = value;
        remember(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_countdown_goes_on_by_the_clock() {
        let mut s = Session::default();
        assert_eq!(s.left(300, 0), 300);
        s.count_down(300, 1000);
        assert_eq!(s.left(300, 1000), 300);
        assert_eq!(s.left(300, 1001), 300);
        assert_eq!(s.left(300, 300_000), 1);
        // The computer slept for a day, or its clock was put back.
        assert_eq!(s.left(300, 86_400_000), 0);
        assert_eq!(s.left(300, -86_400_000), 300);
        s.count_down(300, 2000);
        assert_eq!(s.until, None);
        s.until = Some(2000);
        s.count_down(300, 2000);
        assert_eq!(s.until, Some(302_000));
    }

    #[test]
    fn only_a_long_gap_is_sleep() {
        let ran = Duration::from_secs(1);
        assert_eq!(slept(ran, 1400), Duration::ZERO);
        assert_eq!(slept(ran, -5000), Duration::ZERO);
        assert_eq!(slept(ran, 61_000), Duration::from_mins(1));
    }

    #[test]
    fn tempo_averages_intervals_and_restarts_after_a_pause() {
        let mut s = Session::default();
        let start = Instant::now();
        for i in 0..12 {
            s.beat(start + Duration::from_millis(i * 500))
        }
        assert_eq!(s.bpm(8), Some(120.));
        s.beat(start + Duration::from_secs(10));
        assert_eq!(s.bpm(8), None);
    }
}
