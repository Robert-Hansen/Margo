//! What stays in the file: the settings, and the days with their programs.
use super::*;
use chrono::TimeZone;
use margo_platform::profiles;
use serde::{Deserialize, Serialize};

const FILE: &str = "day.json";
pub const MINUTES: usize = 24 * 60;
/// So many programs of a day have a colour of their own.
pub const COLORS: usize = 8;

#[derive(Clone, Serialize, Deserialize)]
pub struct Program {
    pub name: String,
    pub seconds: u32,
    /// The number of its colour. Only those with the most time have one, and they keep it.
    pub color: Option<usize>,
}

/// One day. The time of each program is exact, and each minute belongs to one program.
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
pub struct Day {
    pub date: NaiveDate,
    programs: Vec<Program>,
    /// The number of the program that had most of each minute, as it stands in `programs`.
    minutes: Vec<Option<usize>>,
    /// The minute that goes on, with the seconds of each program in it.
    current: (usize, Vec<(usize, u32)>),
}

/// A day in the file. The minutes are runs: the first one, how many, and the program.
#[derive(Serialize, Deserialize)]
struct Stored {
    date: NaiveDate,
    programs: Vec<Program>,
    runs: Vec<[usize; 3]>,
}

impl From<Stored> for Day {
    fn from(stored: Stored) -> Self {
        let mut day = Self::new(stored.date);
        day.programs = stored.programs;
        // A file that somebody changed by hand must not stop Margo.
        for [from, count, program] in stored.runs {
            let to = from.saturating_add(count).min(MINUTES);
            if from < to && program < day.programs.len() {
                day.minutes[from..to].fill(Some(program))
            }
        }
        day
    }
}

impl From<Day> for Stored {
    fn from(day: Day) -> Self {
        let blocks = day.blocks([0, MINUTES as u32], 1, None);
        let run = |b: Block| [b.from as usize, (b.to - b.from) as usize, b.program];
        Self {
            date: day.date,
            runs: blocks.into_iter().map(run).collect(),
            programs: day.programs,
        }
    }
}

/// Some minutes that belong to one program. `to` is the minute after them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    pub from: u32,
    pub to: u32,
    /// Its number for [`Day::program`].
    pub program: usize,
}

impl Day {
    pub(crate) fn new(date: NaiveDate) -> Self {
        Self {
            date,
            programs: Vec::new(),
            minutes: vec![None; MINUTES],
            current: (MINUTES, Vec::new()),
        }
    }

    pub fn program(&self, number: usize) -> &Program {
        &self.programs[number]
    }

    pub fn find(&self, name: &str) -> Option<&Program> {
        self.programs.iter().find(|p| p.name == name)
    }

    /// The programs with the most time first. Those that were there for some seconds only are
    /// left out.
    pub fn ranked(&self) -> Vec<&Program> {
        let mut all: Vec<_> = self.programs.iter().filter(|p| p.seconds >= 60).collect();
        all.sort_by(|a, b| (b.seconds, &a.name).cmp(&(a.seconds, &b.name)));
        all
    }

    /// All seconds of the day.
    pub fn whole(&self) -> u32 {
        self.programs.iter().map(|p| p.seconds).sum()
    }

    pub(crate) fn add(&mut self, name: &str, minute: usize, seconds: u32) {
        let found = self.programs.iter().position(|p| p.name == name);
        let number = found.unwrap_or_else(|| {
            self.programs.push(Program {
                name: name.to_owned(),
                seconds: 0,
                color: None,
            });
            self.programs.len() - 1
        });
        self.programs[number].seconds += seconds;
        let (current, shares) = &mut self.current;
        if *current != minute {
            *current = minute;
            shares.clear()
        }
        match shares.iter_mut().find(|(program, _)| *program == number) {
            Some((_, share)) => *share += seconds,
            None => shares.push((number, seconds)),
        }
        let most = shares.iter().max_by_key(|(_, share)| *share);
        self.minutes[minute] = most.map(|(program, _)| *program)
    }

    /// Gives a colour to those with the most time that have none, if possible the one of the
    /// day before.
    fn paint(&mut self, before: Option<&Self>) {
        let mut order: Vec<usize> = (0..self.programs.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse(self.programs[*i].seconds));
        let (top, rest) = order.split_at(order.len().min(COLORS));
        for i in rest {
            self.programs[*i].color = None
        }
        for &i in top {
            if self.programs[i].color.is_some() {
                continue;
            }
            let free = |color: &usize| self.programs.iter().all(|p| p.color != Some(*color));
            let known = before.and_then(|day| day.find(&self.programs[i].name)?.color);
            let known = known.filter(|color| *color < COLORS && free(color));
            let color = known.or_else(|| (0..COLORS).find(free));
            self.programs[i].color = color
        }
    }

    fn remove(&mut self, name: &str) {
        let Some(gone) = self.programs.iter().position(|p| p.name == name) else {
            return;
        };
        self.programs.remove(gone);
        self.current = (MINUTES, Vec::new());
        for minute in &mut self.minutes {
            let left = minute.filter(|program| *program != gone);
            *minute = left.map(|program| program - usize::from(program > gone))
        }
    }

    /// The first minute with something in it, and the one after the last.
    pub fn ends(&self) -> Option<[u32; 2]> {
        let first = self.minutes.iter().position(Option::is_some)?;
        let last = self.minutes.iter().rposition(Option::is_some)?;
        Some([first as u32, last as u32 + 1])
    }

    /// What was in front, in steps of so many minutes, each for the program that had most of
    /// it. `only` takes every step in which it was in front at all.
    pub fn blocks(&self, [from, to]: [u32; 2], step: u32, only: Option<&str>) -> Vec<Block> {
        let step = step.max(1);
        let only = only.and_then(|name| self.programs.iter().position(|p| p.name == name));
        let mut blocks: Vec<Block> = Vec::new();
        for start in (from..to).step_by(step as usize) {
            let end = (start + step).min(to);
            let part = &self.minutes[start as usize..end as usize];
            let count = |who: Option<usize>| part.iter().filter(|p| **p == who).count();
            let picked = only.filter(|p| count(Some(*p)) > 0);
            let most = || part.iter().copied().max_by_key(|who| count(*who)).flatten();
            let Some(program) = picked.or_else(most) else {
                continue;
            };
            match blocks.last_mut() {
                Some(b) if b.to == start && b.program == program => b.to = end,
                _ => blocks.push(Block {
                    from: start,
                    to: end,
                    program,
                }),
            }
        }
        blocks
    }

    /// The longest time in which every pause is shorter than `pause` minutes.
    pub(crate) fn longest(&self, pause: u32) -> Option<[u32; 2]> {
        let long = |part: Option<[u32; 2]>| part.map_or(0, |[from, to]| to - from);
        let mut best = None;
        let mut now: Option<[u32; 2]> = None;
        let minutes = self.minutes.iter().enumerate();
        for (i, _) in minutes.filter(|(_, program)| program.is_some()) {
            let i = i as u32;
            now = match now {
                Some([from, to]) if i - to < pause => Some([from, i + 1]),
                _ => Some([i, i + 1]),
            };
            if long(now) > long(best) {
                best = now
            }
        }
        best
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// After so many minutes without a key or touch, nobody is there. Zero means never.
    pub away: u32,
    /// For how many days times are kept, today included.
    pub keep: u32,
    /// The programs that are left out.
    pub without: Vec<String>,
    /// The oldest first.
    days: Vec<Day>,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            away: 5,
            keep: 7,
            without: Vec::new(),
            days: Vec::new(),
        }
    }
}

impl Kept {
    pub(crate) fn load() -> Self {
        let mut damaged = false;
        // Others are put aside, but this one would then keep its days for longer than promised.
        let parse = |bytes: &[u8]| {
            let kept = serde_json::from_slice(bytes);
            damaged = kept.is_err();
            Some(kept.unwrap_or_default())
        };
        let stored = profiles::stored();
        let kept = stored.then(|| profiles::read(0, FILE, parse)).flatten();
        let mut kept: Self = kept.unwrap_or_default();
        if damaged {
            kept.save();
        }
        kept.keep = kept.keep.max(1);
        kept.days.sort_by_key(|day| day.date);
        kept.days.dedup_by_key(|day| day.date);
        kept
    }

    /// Writes the file, and says whether that went well.
    pub(crate) fn save(&self) -> bool {
        if !profiles::stored() {
            return true;
        }
        let text = serde_json::to_vec(self).unwrap_or_default();
        let saved = profiles::write(0, FILE, &text).is_ok();
        if !saved && !profiles::held() {
            margo_log::warning("app", "The times of programs could not be saved")
        }
        saved
    }

    /// Forgets all days here and in the file. If that fails, everything stays.
    pub(crate) fn erase(&mut self) -> bool {
        let days = std::mem::take(&mut self.days);
        // A file that may not be written can still go as a whole.
        let gone = self.save() || std::fs::remove_file(profiles::file(0, FILE)).is_ok();
        if !gone {
            self.days = days
        }
        gone
    }

    pub fn days(&self) -> &[Day] {
        &self.days
    }

    pub fn day(&self, date: NaiveDate) -> Option<&Day> {
        self.days.iter().find(|day| day.date == date)
    }

    pub(crate) fn day_mut(&mut self, date: NaiveDate) -> &mut Day {
        let place = self.days.binary_search_by_key(&date, |day| day.date);
        let place = place.unwrap_or_else(|place| {
            self.days.insert(place, Day::new(date));
            place
        });
        &mut self.days[place]
    }

    /// Every program of which something is known, by its name.
    pub fn names(&self) -> Vec<&str> {
        let all = self.days.iter().flat_map(|day| &day.programs);
        let mut names: Vec<_> = all.map(|p| p.name.as_str()).collect();
        names.sort_by_key(|name| (name.to_lowercase(), *name));
        names.dedup();
        names
    }

    /// Counts the seconds between two moments, minute by minute, each for the day it is in.
    pub(crate) fn add(&mut self, program: &str, mut from: i64, to: i64) {
        while from < to {
            let end = ((from.div_euclid(60) + 1) * 60).min(to);
            if let Some(at) = Local.timestamp_opt(from, 0).single() {
                let day = self.day_mut(at.date_naive());
                day.add(program, minute(at) as usize, (end - from) as u32)
            }
            from = end
        }
        self.paint()
    }

    /// Only the last day changes, so only it needs colours.
    pub(crate) fn paint(&mut self) {
        if let Some((day, before)) = self.days.split_last_mut() {
            day.paint(before.last())
        }
    }

    /// Drops the days that are too old, and says whether there were any.
    pub(crate) fn clean(&mut self, today: NaiveDate) -> bool {
        let count = self.days.len();
        let keep = i64::from(self.keep);
        self.days.retain(|day| (today - day.date).num_days() < keep);
        self.days.len() != count
    }

    pub(crate) fn leave_out(&mut self, program: &str) {
        if !self.without.iter().any(|name| name == program) {
            self.without.push(program.to_owned())
        }
        for day in &mut self.days {
            day.remove(program)
        }
        self.days.retain(|day| !day.programs.is_empty())
    }
}
