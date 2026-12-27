//! Made-up weather, for the library, pictures and tests.
use super::*;

/// Dry for 25 minutes, then a shower.
const SHOWER: [f32; 24] = [
    0., 0., 0., 0., 0., 0.2, 0.6, 1.6, 3.1, 5.2, 8.4, 7.1, 4.6, 5.3, 3.6, 1.8, 0.8, 0.3, 0., 0.,
    0., 0., 0., 0.,
];
/// Degrees, millimetres and the kind of weather.
const HOURS: [(f32, f32, i64); 9] = [
    (6., 0., 3),
    (5., 1.2, 61),
    (5., 0., 3),
    (4., 0., 2),
    (4., 0., 0),
    (3., 0., 0),
    (3., 0.4, 61),
    (3., 0., 3),
    (2., 0., 3),
];

impl State {
    pub fn sample(now: i64) -> Self {
        Self::sampled(now, &SHOWER)
    }

    /// With this rain, in steps of five minutes.
    pub fn sampled(now: i64, rates: &[f32]) -> Self {
        let step = |(i, rate): (usize, &f32)| (now + i as i64 * 300, *rate);
        let rain = Rain {
            steps: rates.iter().enumerate().map(step).collect(),
            every: 300,
            snow: Some(false),
            source: Source::Met,
        };
        let next = (now / 3600 + 1) * 3600;
        // The first hours say the same as the steps.
        let fell = |from: i64| {
            let within = |s: &&(i64, f32)| (from..from + 3600).contains(&s.0);
            let steps: Vec<f32> = rain.steps.iter().filter(within).map(|s| s.1).collect();
            (!steps.is_empty()).then(|| steps.iter().sum::<f32>() / 12.)
        };
        let hour = |(i, (temp, mm, code)): (usize, (f32, f32, i64))| Hour {
            at: next + i as i64 * 3600,
            temp,
            mm: fell(next + i as i64 * 3600).unwrap_or(mm),
            code: match fell(next + i as i64 * 3600) {
                Some(mm) if mm >= DRY => 61,
                Some(_) => 3,
                None => code,
            },
            day: ("08:00".."17:00").contains(&clock(next + i as i64 * 3600).as_str()),
        };
        let wide = Wide {
            rain: rain.clone(),
            hours: HOURS.into_iter().enumerate().map(hour).collect(),
        };
        Self {
            met: Slot::read(rain, now),
            wide: Slot::read(wide, now),
            ..Self::silent(now)
        }
    }

    /// Nobody answers.
    pub fn silent(now: i64) -> Self {
        Self {
            tried: true,
            met: Slot::later(now + LOST),
            wide: Slot::later(now + LOST),
            ..Self::soon()
        }
    }

    /// The first answer is on its way.
    pub fn soon() -> Self {
        Self {
            place: Some(("Copenhagen".into(), 55.6759, 12.5655)),
            loaded: true,
            ..Self::default()
        }
    }
}
