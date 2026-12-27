//! What the forecast means, in words.
use super::*;
use chrono::{Local, TimeZone};
use margo_platform::t;

/// A shorter dry moment between two showers is still rain.
const PAUSE: i64 = 10 * MINUTE;
/// From so many minutes on, what is known counts as two hours. The next forecast adds the rest.
const NEARLY: i64 = 105;

/// The next change of the weather, in seconds since 1970.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Story {
    now: i64,
    /// Whether it rains now.
    pub wet: bool,
    pub snow: bool,
    /// When the rain begins or ends, if that is known.
    pub change: Option<i64>,
    /// When the rain that comes ends again.
    until: Option<i64>,
    /// When it rains most, unless that is right at the start.
    peak: Option<i64>,
    /// How far the forecast goes.
    end: i64,
}

/// Such as 15:55, on the clock of this computer.
pub fn clock(at: i64) -> String {
    let at = Local.timestamp_opt(at, 0).earliest();
    at.map_or_default(|at| at.format("%H:%M").to_string())
}

/// When it rains, from and until.
fn showers(rain: &Rain) -> Vec<(i64, i64)> {
    let mut all: Vec<(i64, i64)> = Vec::new();
    for (at, _) in rain.steps.iter().filter(|s| s.1 >= DRY) {
        let end = at + rain.every;
        match all.last_mut() {
            Some(last) if at - last.1 <= PAUSE => last.1 = end,
            _ => all.push((*at, end)),
        }
    }
    // The first step can lie a little ahead. Until then it is as in it.
    if let (Some(first), Some(step)) = (all.first_mut(), rain.steps.first())
        && first.0 == step.0
    {
        first.0 = i64::MIN
    }
    all
}

/// When it rains most between two moments, unless that is right at the start.
fn heaviest(rain: &Rain, from: i64, to: i64) -> Option<i64> {
    let steps = rain.steps.iter();
    let mut steps = steps.filter(|s| s.0 + rain.every > from && s.0 < to);
    let first = steps.next()?;
    let most = steps.fold(first, |best, s| if s.1 > best.1 { s } else { best });
    (most.0 != first.0).then_some(most.0)
}

pub fn story(rain: &Rain, snow: bool, now: i64) -> Story {
    let end = rain.end().min(now + AHEAD);
    let next = showers(rain).into_iter().find(|s| s.1 > now && s.0 < end);
    let dry = Story {
        now,
        wet: false,
        snow,
        change: None,
        until: None,
        peak: None,
        end,
    };
    let Some((from, to)) = next else {
        return dry;
    };
    let stops = Some(to).filter(|to| *to < end);
    let wet = from <= now;
    Story {
        wet,
        change: if wet { stops } else { Some(from) },
        until: stops.filter(|_| !wet),
        peak: heaviest(rain, from.max(now), to.min(end)),
        ..dry
    }
}

impl Story {
    fn kind(&self) -> &'static str {
        if self.snow { "snow" } else { "rain" }
    }

    /// The large words: what it is, for how long, and the unit of that.
    pub fn head(&self) -> (String, i64, &'static str) {
        let title = if self.wet {
            t!("weather-rain-for", kind = self.kind())
        } else {
            t!("weather-dry-for").into()
        };
        let left = |at: i64| (at - self.now + MINUTE - 1) / MINUTE;
        let minutes = match self.change {
            Some(at) => left(at),
            None if left(self.end) >= NEARLY => {
                return (title, AHEAD / 3600, t!("weather-rain-hours"));
            }
            None => left(self.end) / 5 * 5,
        };
        (title, minutes, t!("weather-rain-minutes"))
    }

    /// What comes after that.
    pub fn line(&self) -> String {
        let kind = self.kind();
        let peak = self.peak.map_or_else(|| "none".into(), clock);
        let time = clock(match (self.wet, self.change, self.until) {
            (true, Some(at), _) | (false, _, Some(at)) => at,
            _ => self.end,
        });
        match (self.wet, self.change, self.until) {
            (false, None, _) => t!("weather-rain-none", kind = kind, time = time),
            (false, _, Some(_)) => {
                t!("weather-rain-then", kind = kind, time = time, peak = peak)
            }
            (false, ..) => {
                t!("weather-rain-past", kind = kind, time = time, peak = peak)
            }
            (true, Some(_), _) => t!("weather-rain-stops", time = time, peak = peak),
            (true, None, _) => t!("weather-rain-goes-on", time = time, peak = peak),
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// 14:25 on the clock of this computer.
    pub fn now() -> i64 {
        let at = Local.with_ymd_and_hms(2026, 6, 10, 14, 25, 0);
        at.unwrap().timestamp()
    }

    /// Steps of five minutes from now on.
    pub fn rain(rates: &[f32]) -> Rain {
        let step = |(i, rate): (usize, &f32)| (now() + i as i64 * 300, *rate);
        Rain {
            steps: rates.iter().enumerate().map(step).collect(),
            every: 300,
            snow: None,
            source: Source::Met,
        }
    }

    /// Two dry hours, but for these steps.
    fn wet(from: usize, rates: &[f32]) -> Rain {
        let mut all = [0.; 24];
        all[from..from + rates.len()].copy_from_slice(rates);
        rain(&all)
    }

    fn check(rain: &Rain, head: &str, line: &str) {
        let story = story(rain, false, now());
        let (title, number, unit) = story.head();
        assert_eq!(format!("{title} {number} {unit}"), head);
        assert_eq!(story.line(), line);
    }

    #[test]
    fn dry_until_a_shower() {
        let shower = [
            0.2, 0.8, 1.3, 1.9, 2.4, 2.8, 2.2, 1.9, 1.5, 0.9, 0.5, 0.4, 0.2,
        ];
        let line = "Then rain until 15:55, heaviest at 15:15.";
        check(&wet(5, &shower), "Dry for 25 min", line);
        check(&wet(5, &[0.5]), "Dry for 25 min", "Then rain until 14:55.");
        let line = "Then rain until after 16:25, heaviest at 16:20.";
        check(&wet(21, &[0.5, 0.6, 0.9]), "Dry for 105 min", line);
    }

    #[test]
    fn nothing_but_dry() {
        check(&rain(&[0.; 24]), "Dry for 2 hours", "No rain before 16:25.");
        // Too little to feel it.
        check(
            &rain(&[0.05; 24]),
            "Dry for 2 hours",
            "No rain before 16:25.",
        );
        // The forecast can be shorter. Then nobody promises two hours.
        check(&rain(&[0.; 14]), "Dry for 70 min", "No rain before 15:35.");
    }

    #[test]
    fn rain_now() {
        check(&wet(0, &[1.; 8]), "Rain for 40 min", "It stops at 15:05.");
        let line = "It stops at 14:45, heaviest at 14:35.";
        check(&wet(0, &[1., 1., 3., 1.]), "Rain for 20 min", line);
        let line = "It goes on after 16:25.";
        check(&rain(&[1.; 24]), "Rain for 2 hours", line);
    }

    #[test]
    fn a_short_pause_is_no_change() {
        let mut steps = [1.; 24];
        steps[3..5].fill(0.);
        assert_eq!(story(&rain(&steps), false, now()).change, None);
        steps[5] = 0.;
        let change = story(&rain(&steps), false, now()).change;
        assert_eq!(change, Some(now() + 900));
    }

    #[test]
    fn before_the_first_step_it_is_as_in_it() {
        let early = now() - 120;
        assert!(story(&wet(0, &[1.; 4]), false, early).wet);
        assert!(!story(&wet(1, &[1.; 4]), false, early).wet);
    }

    #[test]
    fn minutes_are_rounded_up() {
        let rain = wet(5, &[1.; 3]);
        for (later, minutes) in [(30, 25), (60, 24), (1499, 1)] {
            let story = story(&rain, false, now() + later);
            assert_eq!(story.head().1, minutes);
        }
    }

    #[test]
    fn snow_is_called_snow() {
        let dry = story(&wet(5, &[0.5]), true, now());
        assert_eq!(dry.line(), "Then snow until 14:55.");
        let falls = story(&wet(0, &[0.5]), true, now());
        assert_eq!(falls.head().0, "Snow for");
        margo_platform::language::choose("da-DK");
        assert_eq!(dry.line(), "Derefter sne til 14:55.");
        assert_eq!(falls.head().0, "Sne i");
    }
}
