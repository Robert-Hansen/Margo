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
    pub until: Option<Instant>,
}

impl Session {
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
// Instants only have meaning in this process. Store wall-clock deadlines on disk.
pub type SavedValue = ([u16; 2], u8, i32, Option<f32>, Option<i64>, i32);
pub type Snapshot = (
    HashMap<u64, SavedValue>,
    Option<i64>,
    // Always empty. All coins shared it once, and older files cannot be read without it.
    Option<bool>,
    u64,
    Option<i64>,
);
pub const FILE: &str = "widget-values.json";

pub fn snapshot(s: &Deck) -> Snapshot {
    let now = Instant::now();
    let stamp = Local::now().timestamp_millis();
    let deadline = |t: Instant| stamp + t.saturating_duration_since(now).as_millis() as i64;
    let values = s
        .sessions
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(&id, v)| {
            (
                id,
                (
                    v.scores,
                    v.glasses,
                    v.day,
                    v.tempo,
                    v.until.map(deadline),
                    v.number,
                ),
            )
        })
        .collect();
    (
        values,
        s.end.map(deadline),
        None,
        s.tools.elapsed.as_millis() as u64,
        s.tools
            .running
            .map(|start| stamp - now.saturating_duration_since(start).as_millis() as i64),
    )
}

pub fn restore(s: &mut Deck, saved: Snapshot) {
    let (values, end, _, elapsed, start) = saved;
    let now = Instant::now();
    let stamp = Local::now().timestamp_millis();
    let deadline =
        |t: i64| now + Duration::from_millis(t.saturating_sub(stamp).clamp(0, 3000000) as u64);
    s.end = end.map(deadline);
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
                    until: until.map(deadline),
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

pub fn rollover(s: &mut Deck) {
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

    pub fn set_number(s: &mut Deck, id: u64, value: i32) {
        s.sessions.0.lock().unwrap().entry(id).or_default().number = value;
        remember(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
