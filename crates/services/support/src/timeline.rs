//! When things happened: the lines of the log as marks beside each other, a row for each part.
use chrono::{DateTime, Local, NaiveTime, TimeDelta, TimeZone};
use margo_log::{Level, Line, PARTS};

/// Places for marks in a row. Lines that share one are a single mark.
pub const SLOTS: usize = 96;
/// Minutes between two times below the rows.
const STEPS: [i64; 15] = [
    1, 2, 5, 10, 15, 30, 60, 120, 180, 360, 720, 1440, 2880, 10_080, 43_200,
];
/// Steps between the times below the rows, at most.
const TICKS: i64 = 5;

/// Letters of a line that are shown for its mark.
const SHORT: usize = 80;

/// How far back it goes from the newest line.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Span {
    #[default]
    Hour,
    Day,
    All,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mark {
    pub slot: usize,
    /// `Line::number` of the worst line here, the newest of these.
    pub number: u64,
    pub level: Level,
    /// Whether a line here matches the search. Always, without one.
    pub found: bool,
    pub time: DateTime<Local>,
    /// The start of what the line says.
    pub text: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lane {
    /// In `margo_log::PARTS`.
    pub part: usize,
    /// From left to right.
    pub marks: Vec<Mark>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Timeline {
    pub from: DateTime<Local>,
    pub to: DateTime<Local>,
    pub lanes: Vec<Lane>,
}

impl Timeline {
    /// `lines` come with whether each matches the search. None without any.
    pub fn new(lines: &[(&Line, bool)], span: Span) -> Option<Self> {
        // The clock may have been set back, so the last line is not always the newest.
        let times = || lines.iter().map(|(l, _)| l.time);
        let (oldest, to) = (times().min()?, times().max()?);
        let from = match span {
            Span::Hour => oldest.max(to - TimeDelta::hours(1)),
            Span::Day => oldest.max(to - TimeDelta::days(1)),
            Span::All => oldest,
        };
        let mut timeline = Self {
            from,
            to,
            lanes: Vec::new(),
        };
        let mut rows = vec![[None::<(&Line, bool)>; SLOTS]; PARTS.len()];
        for &(line, found) in lines {
            let Some((part, slot)) = timeline.place(line) else {
                continue;
            };
            let worth = |(l, found): (&Line, bool)| {
                let bad = std::cmp::Reverse(l.level as u8);
                (found, bad, l.number)
            };
            let here = &mut rows[part][slot];
            if here.is_none_or(|old| worth((line, found)) > worth(old)) {
                *here = Some((line, found))
            }
        }
        let mark = |(slot, here): (usize, Option<(&Line, bool)>)| {
            let (line, found) = here?;
            Some(Mark {
                slot,
                number: line.number,
                level: line.level,
                found,
                time: line.time,
                text: short(&line.text),
            })
        };
        let lanes = rows.into_iter().enumerate().map(|(part, row)| Lane {
            part,
            marks: row.into_iter().enumerate().filter_map(mark).collect(),
        });
        timeline.lanes = lanes.filter(|lane| !lane.marks.is_empty()).collect();
        Some(timeline)
    }

    /// How far a moment is from the left, where 1 is the right end.
    fn along(&self, time: DateTime<Local>) -> f32 {
        let all = (self.to - self.from).num_milliseconds();
        if all <= 0 {
            return 1.;
        }
        ((time - self.from).num_milliseconds() as f64 / all as f64) as f32
    }

    /// The part and the slot of a line, when it is in view.
    pub fn place(&self, line: &Line) -> Option<(usize, usize)> {
        let part = PARTS.iter().position(|p| *p == line.part)?;
        let slot = self.along(line.time) * (SLOTS - 1) as f32;
        let inside = self.from <= line.time && line.time <= self.to;
        inside.then_some((part, slot.round() as usize))
    }

    /// The line of the mark nearest to `at`, where 0 is the left end of the row and 1 the right.
    /// Marks that do not match the search are left out.
    pub fn nearest(&self, part: usize, at: f32) -> Option<u64> {
        let lane = self.lanes.iter().find(|l| l.part == part)?;
        let slot = at * SLOTS as f32 - 0.5;
        let far = |m: &&Mark| (m.slot as f32 - slot).abs();
        let mark = lane
            .marks
            .iter()
            .filter(|m| m.found)
            .min_by(|a, b| far(a).total_cmp(&far(b)))?;
        Some(mark.number)
    }

    /// Where the middle of a slot is in a row this wide.
    pub fn x(slot: f32, w: f32) -> f32 {
        (slot + 0.5) / SLOTS as f32 * w
    }

    /// Round times to write below the rows, each with its slot.
    pub fn ticks(&self) -> Vec<(f32, DateTime<Local>)> {
        let minutes = (self.to - self.from).num_minutes();
        let fits = |step: &i64| minutes / step <= TICKS;
        let step = STEPS.into_iter().find(fits).unwrap_or(minutes / TICKS);
        // Counted from midnight, so that they are round.
        let midnight = self.from.date_naive().and_time(NaiveTime::MIN);
        let first = (self.from.naive_local() - midnight).num_minutes() / step;
        (first..=first + TICKS + 2)
            .filter_map(|n| {
                let time = midnight + TimeDelta::minutes(n * step);
                // Some times do not exist when the clock goes forward.
                Local.from_local_datetime(&time).earliest()
            })
            .filter(|t| self.from <= *t && *t <= self.to)
            .map(|t| (self.along(t) * (SLOTS - 1) as f32, t))
            .collect()
    }
}

/// The first row of a text, or the whole words of it that fit.
fn short(text: &str) -> String {
    let row = text.lines().next().unwrap_or_default();
    let Some((end, _)) = row.char_indices().nth(SHORT) else {
        return row.into();
    };
    let row = &row[..end];
    let end = row.rfind(char::is_whitespace).unwrap_or(end);
    format!("{} …", row[..end].trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Level::{Debug, Error, Info, Warning};

    fn at(minute: i64) -> DateTime<Local> {
        let start = Local.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();
        start + TimeDelta::minutes(minute)
    }

    /// Lines of the part music, each with its minute after noon and its level.
    fn made(lines: &[(i64, Level)]) -> Vec<Line> {
        let line = |(i, &(minute, level)): (usize, &(i64, Level))| Line {
            number: i as u64,
            time: at(minute),
            level,
            part: "music".into(),
            text: "Something".into(),
            times: 1,
        };
        lines.iter().enumerate().map(line).collect()
    }

    fn drawn(lines: &[Line], span: Span) -> Timeline {
        let all: Vec<_> = lines.iter().map(|l| (l, true)).collect();
        Timeline::new(&all, span).unwrap()
    }

    #[test]
    fn lines_that_share_a_place_show_the_worst() {
        let lines = [(0, Info), (0, Error), (0, Error), (0, Warning), (60, Debug)];
        let t = drawn(&made(&lines), Span::All);
        assert_eq!(t.lanes.len(), 1, "only parts that have lines");
        let marks = &t.lanes[0].marks;
        assert_eq!((marks.len(), marks[0].number), (2, 2));
        assert_eq!((marks[0].slot, marks[1].slot), (0, SLOTS - 1));
    }

    #[test]
    fn a_match_comes_before_a_worse_line() {
        let lines = made(&[(0, Error), (0, Info), (60, Info)]);
        let all = [(&lines[0], false), (&lines[1], true), (&lines[2], false)];
        let marks = &Timeline::new(&all, Span::All).unwrap().lanes[0].marks;
        assert_eq!((marks[0].number, marks[0].found), (1, true));
        assert!(!marks[1].found);
        let t = Timeline::new(&all, Span::All).unwrap();
        assert_eq!(t.nearest(t.lanes[0].part, 1.), Some(1), "only matches");
    }

    #[test]
    fn it_ends_with_the_newest_line_also_when_the_clock_was_set_back() {
        let lines = made(&[(0, Info), (300, Info), (250, Info), (270, Error)]);
        let t = drawn(&lines, Span::Hour);
        assert_eq!((t.from, t.to), (at(240), at(300)));
        assert_eq!(t.lanes[0].marks.len(), 3);
        assert_eq!(t.place(&lines[0]), None);
        assert_eq!(drawn(&lines, Span::Day).from, at(0));
    }

    #[test]
    fn a_single_moment_has_a_place() {
        assert_eq!(Timeline::new(&[], Span::Hour), None);
        let t = drawn(&made(&[(5, Info), (5, Warning)]), Span::Hour);
        assert_eq!(t.lanes[0].marks.len(), 1);
        assert_eq!(t.nearest(t.lanes[0].part, 0.), Some(1));
        assert!(t.ticks().len() <= 1);
    }

    #[test]
    fn a_press_finds_the_nearest_mark() {
        let t = drawn(&made(&[(0, Info), (30, Info), (60, Info)]), Span::All);
        let music = t.lanes[0].part;
        for (at, number) in [(0., 0), (0.2, 0), (0.3, 1), (0.6, 1), (1., 2)] {
            assert_eq!(t.nearest(music, at), Some(number), "{at}");
        }
        assert_eq!(t.nearest(music + 1, 0.5), None);
    }

    #[test]
    fn times_are_round_and_few_for_every_length() {
        for minutes in [1, 7, 64, 60 * 5, 60 * 24, 60 * 24 * 9, 60 * 24 * 900] {
            let t = drawn(&made(&[(3, Info), (3 + minutes, Info)]), Span::All);
            let ticks = t.ticks();
            assert!((1..=6).contains(&ticks.len()), "{minutes}: {ticks:?}");
            let inside = |slot: f32| (0. ..SLOTS as f32).contains(&slot);
            assert!(ticks.iter().all(|(slot, _)| inside(*slot)));
        }
        let t = drawn(&made(&[(-23, Info), (41, Info)]), Span::All);
        let name = |t: &(f32, DateTime<Local>)| t.1.format("%H:%M").to_string();
        let names: Vec<_> = t.ticks().iter().map(name).collect();
        assert_eq!(names, ["11:45", "12:00", "12:15", "12:30"]);
    }

    #[test]
    fn a_long_text_is_cut_between_words() {
        assert_eq!(short("Broke\nat main.rs"), "Broke");
        assert_eq!(short(&"å".repeat(80)), "å".repeat(80));
        assert_eq!(short(&"å".repeat(81)), "å".repeat(80) + " …");
        let long = short(&"word ".repeat(30));
        assert!(
            long.ends_with("word …") && long.chars().count() <= 82,
            "{long}"
        );
    }

    #[test]
    fn unknown_parts_have_no_row() {
        let mut lines = made(&[(0, Info), (1, Info)]);
        lines[0].part = "later".into();
        assert_eq!(drawn(&lines, Span::All).lanes[0].marks.len(), 1);
    }
}
