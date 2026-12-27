//! What people chose and typed, and the reminders they set. It stays when Margo closes.
use super::{Area, MINUTE, Money, Place, Slot, Source, Zone, time};
use chrono::Days;
use margo_platform::{language, profiles};
use rune::TextEdit;
use serde::{Deserialize, Serialize};

const FILE: &str = "power.json";
/// A dishwasher, a washing machine and a car.
pub const JOBS: usize = 3;

#[derive(Clone, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Choice {
    /// Goes by the place.
    #[default]
    Auto,
    /// The prices that people type.
    Own,
    Area(String),
}

/// What is added to a market price. It only counts in the currency it was typed for.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Fees {
    pub currency: String,
    /// For each kWh, before tax.
    pub add: f64,
    /// In percent.
    pub tax: f64,
}

impl Fees {
    pub fn on(&self, price: f64) -> f64 {
        (price + self.add) * (1. + self.tax / 100.)
    }
}

/// Prices where nobody publishes them.
#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
pub struct Own {
    /// None goes by the place.
    pub currency: Option<String>,
    pub usual: Option<f64>,
    pub cheap: Option<f64>,
    /// When the cheap hours begin and end, in minutes since midnight. The same twice is never.
    pub from: u32,
    pub to: u32,
}

impl Own {
    fn price(&self, minute: u32) -> Option<f64> {
        let cheap = if self.from <= self.to {
            (self.from..self.to).contains(&minute)
        } else {
            minute >= self.from || minute < self.to
        };
        self.cheap.filter(|_| cheap).or(self.usual)
    }

    /// Today and tomorrow, in half hours.
    pub fn slots(&self, now: i64, zone: Zone) -> Vec<Slot> {
        const STEP: i64 = 30 * MINUTE;
        let today = time::local(now, zone).date();
        let ends = time::midnight(today + Days::new(2), zone);
        let starts = (time::midnight(today, zone)..ends).step_by(STEP as usize);
        let one = |at| {
            Some(Slot {
                at,
                until: at + STEP,
                price: self.price(time::minute(at, zone))?,
            })
        };
        starts.filter_map(one).collect()
    }
}

/// Something that needs a lot of electricity.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Job {
    pub minutes: u32,
    pub kwh: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Reminder {
    pub job: usize,
    pub at: i64,
    /// When it would be done.
    pub until: i64,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub choice: Choice,
    pub fees: Fees,
    pub own: Own,
    pub jobs: [Job; JOBS],
    /// Which of them the widget shows.
    pub job: usize,
    pub reminders: Vec<Reminder>,
    /// The time zone of a place, so that it is asked for only once.
    pub zone: Option<(Place, String)>,
}

impl Default for Kept {
    fn default() -> Self {
        let job = |minutes, kwh| Job { minutes, kwh };
        Self {
            choice: Choice::Auto,
            fees: Fees::default(),
            own: Own::default(),
            jobs: [job(120, 1.1), job(180, 1.4), job(300, 35.)],
            job: 0,
            reminders: Vec::new(),
            zone: None,
        }
    }
}

impl Kept {
    pub fn load() -> Self {
        let stored = profiles::stored();
        let mut kept: Self = stored
            .then(|| profiles::json(0, FILE))
            .flatten()
            .unwrap_or_default();
        // A file that somebody changed by hand must not stop Margo.
        kept.job = kept.job.min(JOBS - 1);
        kept.reminders.retain(|r| r.job < JOBS);
        for job in &mut kept.jobs {
            job.minutes = job.minutes.clamp(5, 1440)
        }
        kept
    }

    pub fn save(&self) {
        if !profiles::stored() {
            return;
        }
        let text = serde_json::to_vec(self).unwrap_or_default();
        if profiles::write(0, FILE, &text).is_err() {
            margo_log::warning(
                "connections",
                "The settings for power prices could not be saved",
            )
        }
    }

    /// The fees that count for the prices of an area.
    pub fn fees(&self, area: &Area) -> Option<&Fees> {
        let fits = self.fees.currency == area.currency && area.source != Source::Octopus;
        fits.then_some(&self.fees)
    }
}

/// A number with a point or a comma.
fn number(text: &str) -> Option<f64> {
    let number: f64 = text.trim().replace(',', ".").parse().ok()?;
    number.is_finite().then_some(number)
}

/// Such as 23:00, or 23.
fn clock(text: &str) -> Option<u32> {
    let (hours, minutes) = text.split_once([':', '.']).unwrap_or((text, "0"));
    let (hours, minutes): (u32, u32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some(hours * 60 + minutes)
}

/// Such as 2.5 or 2:30, in minutes.
fn length(text: &str) -> Option<u32> {
    let minutes = if text.contains(':') {
        clock(text)?
    } else {
        (number(text)? * 60.).round() as u32
    };
    (5..=1440).contains(&minutes).then_some(minutes)
}

fn say(value: f64) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    language::point(text.into())
}

/// Something to type in the settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Add,
    Tax,
    Usual,
    Cheap,
    From,
    To,
    Hours(usize),
    Energy(usize),
}

impl Field {
    const ALL: [Self; 6 + 2 * JOBS] = [
        Self::Add,
        Self::Tax,
        Self::Usual,
        Self::Cheap,
        Self::From,
        Self::To,
        Self::Hours(0),
        Self::Hours(1),
        Self::Hours(2),
        Self::Energy(0),
        Self::Energy(1),
        Self::Energy(2),
    ];

    fn index(self) -> usize {
        let found = Self::ALL.iter().position(|f| *f == self);
        found.expect("every field is in the list")
    }

    /// What stands in it now. Prices are in the unit of the widget, such as cents.
    pub fn read(self, kept: &Kept, money: &Money) -> String {
        let price = |price: f64| say(price * money.parts());
        let time = |at: u32| format!("{:02}:{:02}", at / 60, at % 60);
        // What was typed for another currency does not count.
        let fees = Some(&kept.fees).filter(|f| f.currency == money.code);
        match self {
            Self::Add => fees.map_or_default(|f| price(f.add)),
            Self::Tax => fees.map_or_default(|f| say(f.tax)),
            Self::Usual => kept.own.usual.map_or_default(price),
            Self::Cheap => kept.own.cheap.map_or_default(price),
            Self::From => time(kept.own.from),
            Self::To => time(kept.own.to),
            Self::Hours(i) => say(f64::from(kept.jobs[i].minutes) / 60.),
            Self::Energy(i) => say(kept.jobs[i].kwh),
        }
    }

    /// Takes over what somebody typed. None when it makes no sense, and nothing changes.
    pub fn write(self, text: &str, kept: &mut Kept, money: &Money) -> Option<()> {
        let text = text.trim();
        let price = |text: &str| Some(number(text)? / money.parts());
        let own = |text: &str| match text {
            "" => Some(None),
            text => price(text).map(Some),
        };
        let filled = if text.is_empty() { "0" } else { text };
        match self {
            Self::Add | Self::Tax => {
                let mut fees = if kept.fees.currency == money.code {
                    kept.fees.clone()
                } else {
                    Fees {
                        currency: money.code.into(),
                        ..Fees::default()
                    }
                };
                if self == Self::Add {
                    fees.add = price(filled)?
                } else {
                    let tax = number(filled)?;
                    fees.tax = (0. ..=200.).contains(&tax).then_some(tax)?
                }
                kept.fees = fees
            }
            Self::Usual => kept.own.usual = own(text)?,
            Self::Cheap => kept.own.cheap = own(text)?,
            Self::From => kept.own.from = clock(text)?,
            Self::To => kept.own.to = clock(text)?,
            Self::Hours(i) => kept.jobs[i].minutes = length(text)?,
            Self::Energy(i) => {
                let kwh = number(text)?;
                kept.jobs[i].kwh = (0. ..=1000.).contains(&kwh).then_some(kwh)?
            }
        }
        Some(())
    }
}

/// What stands in the fields of the settings.
#[derive(Default)]
pub struct Form {
    fields: [TextEdit; Field::ALL.len()],
}

impl Form {
    pub fn new(kept: &Kept, money: &Money) -> Self {
        Self {
            fields: Field::ALL.map(|f| TextEdit::new(f.read(kept, money))),
        }
    }

    pub fn field(&self, field: Field) -> &TextEdit {
        &self.fields[field.index()]
    }

    pub fn field_mut(&mut self, field: Field) -> &mut TextEdit {
        &mut self.fields[field.index()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::tests::tz;
    use crate::{best::average, cheapest, money};
    use chrono::NaiveDate;

    fn typed(field: Field, text: &str, kept: &mut Kept, code: &str) -> Option<String> {
        let money = money(code).unwrap();
        field.write(text, kept, money)?;
        Some(field.read(kept, money))
    }

    #[test]
    fn people_type_what_they_like() {
        let kept = &mut Kept::default();
        let mut type_in = |field, text| typed(field, text, kept, "DKK");
        assert_eq!(type_in(Field::Hours(0), "2,5").as_deref(), Some("2.5"));
        assert_eq!(type_in(Field::Hours(0), "1:45").as_deref(), Some("1.75"));
        assert_eq!(type_in(Field::Energy(2), "40").as_deref(), Some("40"));
        assert_eq!(type_in(Field::From, "23").as_deref(), Some("23:00"));
        assert_eq!(type_in(Field::To, "6:30").as_deref(), Some("06:30"));
        assert_eq!(type_in(Field::Tax, "25").as_deref(), Some("25"));
        assert_eq!(type_in(Field::Tax, "").as_deref(), Some("0"));
        assert_eq!(type_in(Field::Usual, "").as_deref(), Some(""));
        for (field, text) in [
            (Field::Hours(0), "0"),
            (Field::Hours(0), "25"),
            (Field::Hours(0), "-1"),
            (Field::From, "24:00"),
            (Field::To, "7:75"),
            (Field::Tax, "-5"),
            (Field::Energy(0), "a lot"),
            (Field::Add, "inf"),
        ] {
            assert_eq!(type_in(field, text), None, "{field:?} {text}")
        }
    }

    #[test]
    fn prices_are_typed_in_the_unit_of_the_widget() {
        let kept = &mut Kept::default();
        assert_eq!(typed(Field::Add, "12.5", kept, "EUR").unwrap(), "12.5");
        assert!((kept.fees.add - 0.125).abs() < 1e-9);
        // They say nothing about another currency.
        assert_eq!(Field::Add.read(kept, money("NOK").unwrap()), "");
        typed(Field::Tax, "20", kept, "EUR").unwrap();
        assert!((kept.fees.on(0.075) - 0.24).abs() < 1e-9);
        typed(Field::Tax, "25", kept, "NOK").unwrap();
        assert_eq!((kept.fees.add, kept.fees.tax), (0., 25.));
    }

    #[test]
    fn fees_do_not_count_twice() {
        let mut kept = Kept::default();
        kept.fees = Fees {
            currency: "GBP".into(),
            add: 0.1,
            tax: 5.,
        };
        assert!(kept.fees(crate::area("GB-C").unwrap()).is_none());
        assert!(kept.fees(crate::area("NI").unwrap()).is_some());
        assert!(kept.fees(crate::area("DK1").unwrap()).is_none());
    }

    fn night() -> Own {
        Own {
            usual: Some(0.3),
            cheap: Some(0.1),
            from: 23 * 60,
            to: 7 * 60,
            ..Own::default()
        }
    }

    #[test]
    fn own_prices_say_when_to_start() {
        let zone = Some(tz("America/New_York"));
        let day = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let now = time::midnight(day, zone) + 17 * 3600;
        let slots = night().slots(now, zone);
        assert_eq!(slots.len(), 96);
        let best = cheapest(&slots, 2 * 3600, now).unwrap();
        assert_eq!(time::clock(best.at, zone), "23:00");
        assert!((best.less - 0.2).abs() < 1e-9);
        // Without cheap hours, one time is as good as another.
        let flat = Own {
            to: 23 * 60,
            ..night()
        };
        assert_eq!(cheapest(&flat.slots(now, zone), 3600, now).unwrap().at, now);
        assert!(Own::default().slots(now, zone).is_empty());
    }

    #[test]
    fn cheap_hours_follow_the_clock_when_it_changes() {
        let zone = Some(tz("America/New_York"));
        for (month, day, hours) in [(3, 8, 47), (11, 1, 49), (6, 1, 48)] {
            let day = NaiveDate::from_ymd_opt(2026, month, day).unwrap();
            let start = time::midnight(day, zone);
            let slots = night().slots(start, zone);
            assert_eq!(slots.len(), hours * 2);
            let seven = slots.iter().find(|s| s.price > 0.2).unwrap().at;
            assert_eq!(time::clock(seven, zone), "07:00");
            assert!(average(&slots, start, start + 40 * 3600).is_some());
        }
    }
}
