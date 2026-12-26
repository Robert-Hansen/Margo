use super::Deck;
use crate::{profiles, t};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub const FILE: &str = "chart-speed.json";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Speed {
    Off,
    Slow,
    #[default]
    Normal,
    Fast,
}

impl Speed {
    pub const ALL: [Self; 4] = [Self::Off, Self::Slow, Self::Normal, Self::Fast];

    pub fn duration(self) -> Duration {
        Duration::from_millis(match self {
            Self::Off => 0,
            Self::Slow => 600,
            Self::Normal => 320,
            Self::Fast => 160,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub speed: Speed,
    pub markers: bool,
    /// Themes stand still.
    pub still: bool,
    /// The most pictures per second on the display. Without it, as many as the monitor shows.
    pub rate: Option<u32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: Speed::Normal,
            markers: true,
            still: false,
            rate: None,
        }
    }
}

impl Settings {
    /// What can be chosen for `rate`.
    pub const RATES: [Option<u32>; 4] = [Some(15), Some(30), Some(60), None];

    /// Pictures per second on a monitor that shows `monitor` of them.
    pub fn pictures(self, monitor: u32) -> u32 {
        self.rate.map_or(monitor, |rate| rate.min(monitor))
    }

    pub fn load(profile: u64) -> Self {
        if !profiles::stored() {
            return Self::default();
        }
        profiles::read(profile, FILE, |b| {
            serde_json::from_slice(b).ok().or_else(|| {
                serde_json::from_slice::<Speed>(b).ok().map(|speed| Self {
                    speed,
                    ..Self::default()
                })
            })
        })
        .unwrap_or_default()
    }

    pub fn apply(self, s: &mut Deck) {
        if s.access.viewer {
            return;
        }
        if s.chart_settings.speed != self.speed {
            // Discard in-flight frames so switching back on never replays a stale sample.
            s.activity.motion = Motion::default();
        }
        s.chart_settings = self;
        if profiles::stored()
            && profiles::write(s.profile, FILE, &serde_json::to_vec(&self).unwrap()).is_err()
        {
            s.status = t!("charts-not-saved").into();
        }
        if s.active {
            crate::sync(s)
        }
    }
}

#[derive(Default, Clone)]
pub struct Motion(pub Arc<Mutex<Frames>>);

#[derive(Default)]
pub struct Frames {
    pub tracks: HashMap<u64, Track>,
    pub latest: Option<Instant>,
    pub cleaned: Option<Instant>,
}

pub struct Track {
    pub from: Vec<Option<f32>>,
    pub target: Vec<Option<f32>>,
    pub start: Instant,
    pub seen: Instant,
}

impl Track {
    pub fn sample(&self, now: Instant, span: Duration, out: &mut [Option<f32>]) {
        let t = (now.duration_since(self.start).as_secs_f32() / span.as_secs_f32()).min(1.);
        if t >= 1. {
            out.copy_from_slice(&self.target);
            return;
        }
        let ease = t * t * (3. - 2. * t);
        for ((slot, &a), &b) in out.iter_mut().zip(&self.from).zip(&self.target) {
            *slot = match (a, b) {
                (Some(a), Some(b)) => Some(a + (b - a) * ease),
                _ => b,
            };
        }
    }
}

impl Frames {
    pub fn render(&mut self, key: u64, data: &mut [Option<f32>], now: Instant, speed: Speed) {
        let span = speed.duration();
        if span.is_zero() {
            return;
        }
        if self
            .cleaned
            .is_none_or(|t| now.duration_since(t) > Duration::from_secs(3))
        {
            self.tracks
                .retain(|_, v| now.duration_since(v.seen) < Duration::from_secs(5));
            self.cleaned = Some(now);
        }
        let track = self.tracks.entry(key).or_insert_with(|| Track {
            from: data.to_vec(),
            target: data.to_vec(),
            start: now,
            seen: now,
        });
        let stale = now.duration_since(track.seen) > Duration::from_secs(2);
        track.seen = now;
        if track.target != data {
            // Retarget from the visible frame, keeping the newest samples right aligned.
            let mut current = vec![None; track.target.len()];
            track.sample(now, span, &mut current);
            track.from = data
                .iter()
                .enumerate()
                .map(|(i, &v)| {
                    if stale {
                        return v;
                    }
                    let index = (i + current.len()).saturating_sub(data.len());
                    current.get(index).copied().unwrap_or(v)
                })
                .collect();
            track.target = data.to_vec();
            track.start = now;
            if !stale {
                self.latest = Some(now);
            }
        }
        track.sample(now, span, data);
    }
}

impl Motion {
    pub fn active(&self, speed: Speed) -> bool {
        if speed == Speed::Off {
            return false;
        }
        // A little longer, for one last picture at the exact destination in both windows.
        let latest = self.0.lock().unwrap().latest;
        latest.is_some_and(|t| t.elapsed() < speed.duration() + Duration::from_millis(60))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_presets_and_disable_mid_transition() {
        for (speed, ms) in [(Speed::Slow, 600), (Speed::Normal, 320), (Speed::Fast, 160)] {
            let mut f = Frames::default();
            let now = Instant::now();
            f.render(1, &mut [Some(0.)], now, speed);
            f.render(1, &mut [Some(100.)], now, speed);
            let mut mid = [Some(100.)];
            f.render(1, &mut mid, now + Duration::from_millis(ms / 2), speed);
            assert_eq!(mid, [Some(50.)]);
            let mut off = [Some(100.)];
            f.render(1, &mut off, now + Duration::from_millis(ms / 2), Speed::Off);
            assert_eq!(off, [Some(100.)]);
        }
    }

    #[test]
    fn smooth_retarget_and_settle() {
        let mut f = Frames::default();
        let start = Instant::now();
        let mut draw = |ms, key, x| {
            let mut a = [Some(x)];
            f.render(
                key,
                &mut a,
                start + Duration::from_millis(ms),
                Speed::Normal,
            );
            a[0].unwrap()
        };
        assert_eq!(draw(0, 1, 10.), 10.);
        assert_eq!(draw(10, 1, 90.), 10.);
        assert_eq!(draw(170, 1, 90.), 50.);
        assert_eq!(draw(170, 2, 100.), 100.);
        assert_eq!(draw(170, 1, 0.), 50.);
        assert_eq!(draw(330, 1, 0.), 25.);
        assert_eq!(draw(490, 1, 0.), 0.);
        assert_eq!(draw(3500, 1, 78.), 78.);
    }

    #[test]
    fn missing_samples_remain_gaps() {
        let mut f = Frames::default();
        let now = Instant::now();
        f.render(0, &mut [Some(1.), Some(2.)], now, Speed::Normal);
        assert!(f.latest.is_none());
        let mut a = [Some(1.), None, Some(4.)];
        f.render(0, &mut a, now, Speed::Normal);
        assert_eq!(a, [Some(1.), None, Some(2.)]);
    }

    #[test]
    fn fewer_pictures_but_never_more_than_the_monitor_shows() {
        let with = |rate| Settings {
            rate,
            ..Settings::default()
        };
        assert_eq!(with(None).pictures(144), 144);
        assert_eq!(with(Some(30)).pictures(144), 30);
        assert_eq!(with(Some(60)).pictures(50), 50);
        // Files from before the choice.
        let old: Settings =
            serde_json::from_str(r#"{"speed":"Fast","markers":false,"still":true}"#).unwrap();
        assert_eq!((old.rate, old.still), (None, true));
    }
}
