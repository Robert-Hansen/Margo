//! Understands the answers of the services. Prices become one kWh in the main unit of the
//! currency, and times seconds since 1970.
use super::{HOUR, Slot, time::Tz};
use chrono::{DateTime, NaiveDateTime};
use serde_json::Value;

/// More than this for one kWh, in any currency, is a mistake.
const MOST: f64 = 100_000.;

fn list<'a>(all: &'a Value, name: &str) -> Option<&'a [Value]> {
    Some(all[name].as_array()?.as_slice())
}

/// In the order of time, each moment once.
fn sorted(mut all: Vec<Slot>) -> Option<Vec<Slot>> {
    all.retain(|s| s.price.abs() < MOST && s.until > s.at);
    all.sort_by_key(|s| s.at);
    all.dedup_by_key(|s| s.at);
    (!all.is_empty()).then_some(all)
}

/// Prices that only say when they begin. Each counts until the next one, and the last as long as
/// the one before it. A price that is not known is a hole.
fn steps(mut starts: Vec<(i64, Option<f64>)>) -> Option<Vec<Slot>> {
    starts.sort_by_key(|s| s.0);
    let mut last = HOUR;
    let end = |i: usize| {
        let gap = starts.get(i + 1).map(|next| next.0 - starts[i].0);
        // After a hole in the list, nobody knows.
        if let Some(gap) = gap.filter(|gap| (1..=HOUR).contains(gap)) {
            last = gap
        }
        starts[i].0 + last
    };
    let ends: Vec<i64> = (0..starts.len()).map(end).collect();
    let all = starts.into_iter().zip(ends);
    let known = all.filter_map(|((at, price), until)| {
        let price = price?;
        Some(Slot { at, until, price })
    });
    sorted(known.collect())
}

/// Energinet has kroner for a MWh, and times in UTC.
pub fn energinet(text: &str) -> Option<Vec<Slot>> {
    let all: Value = serde_json::from_str(text).ok()?;
    let one = |v: &Value| {
        let at = NaiveDateTime::parse_from_str(v["TimeUTC"].as_str()?, "%Y-%m-%dT%H:%M:%S");
        let at = at.ok()?.and_utc().timestamp();
        Some((at, v["DayAheadPriceDKK"].as_f64().map(|p| p / 1000.)))
    };
    steps(list(&all, "records")?.iter().filter_map(one).collect())
}

/// Energy-Charts has euros for a MWh. `rate` is what one euro costs.
pub fn charts(text: &str, rate: f64) -> Option<Vec<Slot>> {
    let all: Value = serde_json::from_str(text).ok()?;
    // Some areas outside of the euro come in another unit.
    if all["unit"].as_str() != Some("EUR / MWh") {
        return None;
    }
    let both = list(&all, "unix_seconds")?.iter().zip(list(&all, "price")?);
    let paid = |price: &Value| Some(price.as_f64()? * rate / 1000.);
    let one = |(at, price): (&Value, &Value)| Some((at.as_i64()?, paid(price)));
    steps(both.filter_map(one).collect())
}

fn moment(v: &Value) -> Option<i64> {
    let at = DateTime::parse_from_rfc3339(v.as_str()?).ok()?;
    Some(at.timestamp())
}

/// The services for Norway and Sweden are twins. They have the currency for a kWh.
pub fn nordic(text: &str, currency: &str) -> Option<Vec<Slot>> {
    let all: Value = serde_json::from_str(text).ok()?;
    let name = format!("{currency}_per_kWh");
    let one = |v: &Value| {
        Some(Slot {
            at: moment(&v["time_start"])?,
            until: moment(&v["time_end"])?,
            price: v[&name].as_f64()?,
        })
    };
    sorted(all.as_array()?.iter().filter_map(one).collect())
}

/// Octopus has pence for a kWh, with VAT, and the newest first.
pub fn octopus(text: &str) -> Option<Vec<Slot>> {
    let all: Value = serde_json::from_str(text).ok()?;
    let one = |v: &Value| {
        Some(Slot {
            at: moment(&v["valid_from"])?,
            until: moment(&v["valid_to"])?,
            price: v["value_inc_vat"].as_f64()? / 100.,
        })
    };
    sorted(list(&all, "results")?.iter().filter_map(one).collect())
}

/// What one euro costs, from Frankfurter.
pub fn rate(text: &str, currency: &str) -> Option<f64> {
    let all: Value = serde_json::from_str(text).ok()?;
    let mut all = all.as_array()?.iter();
    let rate = all.find(|v| v["base"] == "EUR" && v["quote"] == currency)?["rate"].as_f64()?;
    (rate > 0.).then_some(rate)
}

/// The name of the time zone, from Open-Meteo.
pub fn zone(text: &str) -> Option<String> {
    let all: Value = serde_json::from_str(text).ok()?;
    let name = all["timezone"].as_str()?;
    name.parse::<Tz>().ok()?;
    Some(name.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clock, local, time::tests::tz};
    use chrono::Datelike;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn denmark_in_quarters_of_an_hour() {
        let all = energinet(include_str!("../fixtures/energinet.json")).unwrap();
        assert_eq!(all.len(), 5);
        let zone = Some(tz("Europe/Copenhagen"));
        assert_eq!(clock(all[0].at, zone), "00:00");
        assert!(all.iter().all(|s| s.until - s.at == 900));
        assert!(close(all[0].price, 0.8421) && close(all[2].price, -0.0125));
    }

    #[test]
    fn many_countries_in_euros() {
        let text = include_str!("../fixtures/energy-charts.json");
        let all = charts(text, 1.).unwrap();
        // One price is not known.
        assert_eq!(all.len(), 4);
        assert!(close(all[0].price, 0.0923) && close(all[1].price, -0.004));
        assert_eq!(all[1].until, all[1].at + 900);
        let crowns = charts(text, 25.).unwrap();
        assert!(close(crowns[0].price, 2.3075));
        assert_eq!(charts(&text.replace("EUR", "UAH"), 1.), None);
    }

    #[test]
    fn norway_and_sweden() {
        let day = nordic(include_str!("../fixtures/norway.json"), "NOK").unwrap();
        assert_eq!(day.len(), 3);
        assert_eq!(day[0].until - day[0].at, HOUR);
        assert!(close(day[0].price, 1.01) && close(day[2].price, -0.031));
        assert_eq!(nordic(include_str!("../fixtures/norway.json"), "SEK"), None);
    }

    #[test]
    fn britain_in_half_hours() {
        let all = octopus(include_str!("../fixtures/octopus.json")).unwrap();
        // The newest came first, and one of them twice.
        assert_eq!(all.len(), 3);
        assert!(all.windows(2).all(|w| w[0].until == w[1].at));
        assert_eq!(all[0].until - all[0].at, 1800);
        assert!(close(all[0].price, 0.24801) && close(all[2].price, -0.021));
    }

    #[test]
    fn the_rest_of_the_answers() {
        let rates = r#"[{"date":"2026-12-28","base":"EUR","quote":"CZK","rate":24.49}]"#;
        assert_eq!(rate(rates, "CZK"), Some(24.49));
        assert_eq!(rate(rates, "PLN"), None);
        let found = |name: &str| zone(&format!(r#"{{"timezone":"{name}"}}"#));
        assert_eq!(found("Europe/Oslo").as_deref(), Some("Europe/Oslo"));
        assert_eq!(found("Middle/Earth"), None);
    }

    #[test]
    fn nonsense_is_no_price() {
        for text in ["", "{}", "[]", "Too Many Requests", r#"{"records":[{}]}"#] {
            assert_eq!(energinet(text), None);
            assert_eq!(charts(text, 1.), None);
            assert_eq!(nordic(text, "NOK"), None);
            assert_eq!(octopus(text), None);
            assert_eq!(rate(text, "CZK"), None);
            assert_eq!(zone(text), None);
        }
    }

    #[test]
    fn steps_of_every_length() {
        let from = |at: &[i64]| steps(at.iter().map(|m| (m * 60, Some(1.))).collect()).unwrap();
        let long =
            |at: &[i64]| -> Vec<i64> { from(at).iter().map(|s| (s.until - s.at) / 60).collect() };
        assert_eq!(long(&[0, 60, 120]), [60, 60, 60]);
        assert_eq!(long(&[0, 30, 60]), [30, 30, 30]);
        // Hours yesterday, quarters today, and a hole.
        assert_eq!(long(&[0, 60, 75, 90, 180, 195]), [60, 15, 15, 15, 15, 15]);
        assert_eq!(long(&[0]), [60]);
    }

    /// A day as Norway writes it, with the hours that the clock really has.
    fn written(day: chrono::NaiveDate) -> String {
        let zone = Some(tz("Europe/Oslo"));
        let mut at = crate::time::midnight(day, zone);
        let mut all = Vec::new();
        while local(at, zone).day() == day.day() {
            let say = |at: i64| {
                let here = local(at, zone);
                let offset = here.and_utc().timestamp() - at;
                format!(
                    "{}+{:02}:00",
                    here.format("%Y-%m-%dT%H:%M:%S"),
                    offset / HOUR
                )
            };
            all.push(format!(
                r#"{{"NOK_per_kWh":0.5,"time_start":"{}","time_end":"{}"}}"#,
                say(at),
                say(at + HOUR)
            ));
            at += HOUR
        }
        format!("[{}]", all.join(","))
    }

    #[test]
    fn days_of_23_and_25_hours_have_no_hole() {
        for (month, day, hours) in [(3, 29, 23), (10, 25, 25), (12, 27, 24)] {
            let day = chrono::NaiveDate::from_ymd_opt(2026, month, day).unwrap();
            let all = nordic(&written(day), "NOK").unwrap();
            assert_eq!(all.len(), hours);
            assert!(all.windows(2).all(|w| w[0].until == w[1].at));
        }
    }
}
