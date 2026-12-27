//! What the two services send.
use super::DRY;
use chrono::DateTime;
use serde::Deserialize;
use serde_json::Value;

/// Seconds in a quarter of an hour.
const QUARTER: i64 = 900;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Met,
    OpenMeteo,
}

/// How hard it rains from now on, in steps of the same length.
#[derive(Clone, PartialEq, Debug)]
pub struct Rain {
    /// When each step begins, in seconds since 1970, and its rain in millimetres an hour.
    pub steps: Vec<(i64, f32)>,
    /// How long a step is, in seconds.
    pub every: i64,
    /// Whether it falls as snow. Nobody says so while it is dry.
    pub snow: Option<bool>,
    pub source: Source,
}

impl Rain {
    /// Until when it is known.
    pub fn end(&self) -> i64 {
        self.steps.last().map_or(0, |s| s.0 + self.every)
    }

    /// How hard it rains at a moment, without corners between the steps.
    pub fn at(&self, time: i64) -> f32 {
        // What fell in a quarter of an hour is true for its middle.
        let shift = match self.source {
            Source::Met => 0,
            Source::OpenMeteo => self.every / 2,
        };
        let after = self.steps.partition_point(|s| s.0 + shift <= time);
        let before = after.checked_sub(1).and_then(|i| self.steps.get(i));
        match (before, self.steps.get(after)) {
            (Some(a), Some(b)) => {
                let part = (time - a.0 - shift) as f32 / self.every as f32;
                a.1 + (b.1 - a.1) * part
            }
            (Some(edge), None) | (None, Some(edge)) => edge.1,
            (None, None) => 0.,
        }
    }
}

/// One of the next hours.
#[derive(Clone, PartialEq, Debug)]
pub struct Hour {
    pub at: i64,
    /// In degrees Celsius.
    pub temp: f32,
    /// What falls in this hour, in millimetres.
    pub mm: f32,
    /// The kind of weather, as a number of the WMO.
    pub code: i64,
    pub day: bool,
}

/// An answer of Open-Meteo.
#[derive(Clone, PartialEq, Debug)]
pub struct Wide {
    pub rain: Rain,
    pub hours: Vec<Hour>,
}

fn even(steps: &[(i64, f32)], every: i64) -> bool {
    steps.len() > 1 && every > 0 && steps.windows(2).all(|s| s[1].0 - s[0].0 == every)
}

/// MET Norway. Without its radar there is an answer, but no rain in it.
pub fn met(body: &str) -> Option<Rain> {
    let v: Value = serde_json::from_str(body).ok()?;
    let series = v["properties"]["timeseries"].as_array()?;
    let step = |step: &Value| {
        let at = DateTime::parse_from_rfc3339(step["time"].as_str()?).ok()?;
        let rate = step["data"]["instant"]["details"]["precipitation_rate"].as_f64()?;
        Some((at.timestamp(), rate as f32))
    };
    let steps: Vec<_> = series.iter().map_while(step).collect();
    let every = steps.get(1)?.0 - steps[0].0;
    if !even(&steps, every) {
        return None;
    }
    let symbol = series[0]["data"]["next_1_hours"]["summary"]["symbol_code"].as_str();
    let symbol = symbol.unwrap_or_default();
    let falls = ["rain", "sleet", "snow"].iter().any(|s| symbol.contains(s));
    Some(Rain {
        steps,
        every,
        snow: falls.then(|| symbol.contains("snow")),
        source: Source::Met,
    })
}

/// Whether a kind of weather is snow.
pub fn snows(code: i64) -> bool {
    matches!(code, 71..=77 | 85 | 86)
}

#[derive(Deserialize)]
struct Quarters {
    time: Vec<i64>,
    precipitation: Vec<Option<f32>>,
    weather_code: Vec<Option<i64>>,
}

#[derive(Deserialize)]
struct Hours {
    time: Vec<i64>,
    temperature_2m: Vec<Option<f32>>,
    precipitation: Vec<Option<f32>>,
    weather_code: Vec<Option<i64>>,
    is_day: Vec<Option<u8>>,
}

#[derive(Deserialize)]
struct Reply {
    minutely_15: Quarters,
    hourly: Hours,
}

pub fn open_meteo(body: &str) -> Option<Wide> {
    let Reply {
        minutely_15: q,
        hourly: h,
    } = serde_json::from_str(body).ok()?;
    // Each number is what fell in the quarter before its time.
    let fell = q.time.iter().zip(&q.precipitation);
    let step = |(at, mm): (&i64, &Option<f32>)| Some((at - QUARTER, (*mm)? * 4.));
    let steps: Vec<_> = fell.map_while(step).collect();
    if !even(&steps, QUARTER) {
        return None;
    }
    let mut wet = steps
        .iter()
        .zip(&q.weather_code)
        .filter(|(s, _)| s.1 >= DRY);
    let snow = wet.next().and_then(|(_, code)| code.map(snows));
    let hour = |i: usize| {
        // The rain and the weather of an hour also stand at its end.
        Some(Hour {
            at: *h.time.get(i)?,
            temp: (*h.temperature_2m.get(i)?)?,
            mm: (*h.precipitation.get(i + 1)?)?,
            code: (*h.weather_code.get(i + 1)?)?,
            day: (*h.is_day.get(i)?)? == 1,
        })
    };
    let hours = (0..h.time.len()).map_while(hour).collect();
    let rain = Rain {
        steps,
        every: QUARTER,
        snow,
        source: Source::OpenMeteo,
    };
    Some(Wide { rain, hours })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAIN: &str = include_str!("../fixtures/met.json");
    const BLIND: &str = include_str!("../fixtures/met-no-radar.json");
    const WIDE: &str = include_str!("../fixtures/open-meteo.json");

    #[test]
    fn met_norway_tells_every_five_minutes() {
        let rain = met(RAIN).unwrap();
        assert_eq!((rain.every, rain.snow), (300, Some(true)));
        assert_eq!(rain.steps.len(), 5);
        assert_eq!(rain.steps[2], (1_798_394_100, 1.2));
        assert_eq!(rain.end(), 1_798_393_500 + 5 * 300);
    }

    #[test]
    fn without_the_radar_there_is_no_forecast() {
        for body in [BLIND, "422 Unprocessable Entity", "{}"] {
            assert_eq!(met(body), None);
        }
    }

    #[test]
    fn open_meteo_tells_what_fell_before_each_time() {
        let wide = open_meteo(WIDE).unwrap();
        assert_eq!(wide.rain.every, 900);
        // 0.3 mm in the quarter before 18:15 are 1.2 mm an hour from 18:00 on.
        assert_eq!(wide.rain.steps[2], (1_798_394_400, 1.2));
        assert_eq!(wide.rain.snow, Some(false));
        // The last hour has no end that is known.
        let hours: Vec<_> = wide.hours.iter().map(|h| (h.temp, h.mm, h.code)).collect();
        assert_eq!(hours, [(5.6, 0., 3), (5.1, 0.7, 61)]);
        assert!(wide.hours[0].day && !wide.hours[1].day);
        assert_eq!(open_meteo("{\"error\":true}"), None);
    }

    #[test]
    fn a_gap_at_the_end_only_makes_it_shorter() {
        let short = WIDE.replace("0.30, 0.10]", "0.30, null]");
        assert_eq!(open_meteo(&short).unwrap().rain.steps.len(), 3);
    }

    #[test]
    fn the_line_has_no_corners_between_the_steps() {
        let rain = met(RAIN).unwrap();
        let first = rain.steps[0].0;
        assert_eq!(rain.at(first - 500), 0.);
        assert!((rain.at(first + 450) - 0.6).abs() < 0.01);
        assert_eq!(rain.at(first + 90_000), 0.4);
    }
}
