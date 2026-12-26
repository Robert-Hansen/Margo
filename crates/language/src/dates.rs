//! Dates with the names and the order of the language. Its pattern for each kind of date is a
//! text in `locales`, with the codes of `chrono::format::strftime`.
use crate::{id, text};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone};
use std::fmt::Display;

/// Monday comes first. The short name stands beside the long one.
const DAYS: [[&str; 2]; 7] = [
    [id!("dates-monday"), id!("dates-monday-short")],
    [id!("dates-tuesday"), id!("dates-tuesday-short")],
    [id!("dates-wednesday"), id!("dates-wednesday-short")],
    [id!("dates-thursday"), id!("dates-thursday-short")],
    [id!("dates-friday"), id!("dates-friday-short")],
    [id!("dates-saturday"), id!("dates-saturday-short")],
    [id!("dates-sunday"), id!("dates-sunday-short")],
];
const MONTHS: [[&str; 2]; 12] = [
    [id!("dates-january"), id!("dates-january-short")],
    [id!("dates-february"), id!("dates-february-short")],
    [id!("dates-march"), id!("dates-march-short")],
    [id!("dates-april"), id!("dates-april-short")],
    [id!("dates-may"), id!("dates-may-short")],
    [id!("dates-june"), id!("dates-june-short")],
    [id!("dates-july"), id!("dates-july-short")],
    [id!("dates-august"), id!("dates-august-short")],
    [id!("dates-september"), id!("dates-september-short")],
    [id!("dates-october"), id!("dates-october-short")],
    [id!("dates-november"), id!("dates-november-short")],
    [id!("dates-december"), id!("dates-december-short")],
];

/// The name of a day, where Monday is zero.
pub fn day(index: usize) -> &'static str {
    text(DAYS[index % 7][0])
}

fn names(date: &impl Datelike, pattern: &str) -> String {
    let day = DAYS[date.weekday().num_days_from_monday() as usize];
    let month = MONTHS[date.month0() as usize];
    pattern
        .replace("%A", text(day[0]))
        .replace("%a", text(day[1]))
        .replace("%B", text(month[0]))
        .replace("%b", text(month[1]))
}

/// Writes a date like `format` of chrono, with the names of the chosen language.
pub trait Written {
    fn written(&self, pattern: &str) -> String;
}

impl<Tz: TimeZone<Offset: Display>> Written for DateTime<Tz> {
    fn written(&self, pattern: &str) -> String {
        self.format(&names(self, pattern)).to_string()
    }
}

impl Written for NaiveDateTime {
    fn written(&self, pattern: &str) -> String {
        self.format(&names(self, pattern)).to_string()
    }
}

impl Written for NaiveDate {
    fn written(&self, pattern: &str) -> String {
        self.format(&names(self, pattern)).to_string()
    }
}
