//! Which lines of the log its page shows, and the search in them.
pub mod timeline;
mod told;

pub use timeline::{SLOTS, Span, Timeline};
pub use told::{COPIED, Told, What};

use margo_language::t;
use margo_log::{Level, Line};
use regex::Regex;
use std::{
    ops::Range,
    time::{Duration, Instant},
};

/// How long a search may take. Longer, and the window would stand still while somebody types.
const PATIENCE: Duration = Duration::from_millis(250);

/// What a search does with the lines that do not match.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Mode {
    #[default]
    Filter,
    Highlight,
}

/// Which levels are shown. Each choice also shows what those before it do.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Default, Debug)]
pub enum Show {
    Problems,
    #[default]
    Info,
    Debug,
}

impl Show {
    pub const ALL: [Self; 3] = [Self::Problems, Self::Info, Self::Debug];

    pub fn has(self, level: Level) -> bool {
        let least = match level {
            Level::Error | Level::Warning => Self::Problems,
            Level::Info => Self::Info,
            Level::Debug => Self::Debug,
        };
        self >= least
    }
}

/// How the page is left, also for the next start.
#[derive(Clone, Copy, PartialEq, Default, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Page {
    /// Whether the box with the time line is only its title.
    pub folded: bool,
    /// The same for the box with the lines.
    pub lines_folded: bool,
    /// How high the rows of the time line are together, when somebody chose that.
    pub tall: Option<f32>,
}

/// Everything that decides which lines are shown.
#[derive(PartialEq)]
struct Seen {
    version: u64,
    show: Show,
    part: Option<usize>,
    search: String,
    mode: Mode,
    regex: bool,
    span: Span,
}

pub struct State {
    pub report: bool,
    /// The licenses of everything in Margo, line by line, while their window is open.
    pub licenses: Vec<&'static str>,
    pub graphics: std::cell::OnceCell<String>,
    pub show: Show,
    /// In `margo_log::PARTS`.
    pub part: Option<usize>,
    pub search: rune::TextEdit,
    pub mode: Mode,
    pub regex: bool,
    /// Why the expression does not work.
    pub wrong: Option<String>,
    /// `Line::number` of each line with a match, in Highlight.
    pub hits: Vec<u64>,
    /// The one gone to, in `hits`.
    pub hit: Option<usize>,
    pub follow: bool,
    /// Went to a line, which may be near the end.
    pub gone: bool,
    /// Scrolled up, so that the newest lines are out of sight.
    pub away: bool,
    /// What was copied just now, and what before that.
    pub copied: Option<Told>,
    pub faded: Option<Told>,
    pub shown: Vec<Line>,
    /// How many lines each choice of `Show` has.
    pub counts: [usize; 3],
    /// How many lines there would be without the search.
    pub total: usize,
    /// `Line::number` of the line that somebody chose.
    pub chosen: Option<u64>,
    pub span: Span,
    pub page: Page,
    /// None without lines.
    pub timeline: Option<Timeline>,
    /// Made-up lines instead of the log, for pictures and tests.
    pub made: Option<Vec<Line>>,
    /// The last expression that worked.
    worked: Option<Regex>,
    /// The last one that took too long, so that it is not tried again with every new line.
    slow: Option<String>,
    /// What `shown` was made from. None while the page is closed.
    seen: Option<Seen>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            report: false,
            licenses: Vec::new(),
            graphics: Default::default(),
            show: Show::Info,
            part: None,
            search: rune::TextEdit::new(""),
            mode: Mode::Filter,
            regex: false,
            wrong: None,
            hits: Vec::new(),
            hit: None,
            follow: true,
            gone: false,
            away: false,
            copied: None,
            faded: None,
            shown: Vec::new(),
            counts: [0; 3],
            total: 0,
            chosen: None,
            span: Span::Hour,
            page: Page::default(),
            timeline: None,
            made: None,
            worked: None,
            slow: None,
            seen: None,
        }
    }
}

impl State {
    pub fn new(page: Page) -> Self {
        Self {
            page,
            ..Default::default()
        }
    }

    /// All lines, the oldest first.
    pub fn lines(&self) -> Vec<Line> {
        self.made.clone().unwrap_or_else(margo_log::lines)
    }

    /// Fills `shown`, `counts`, `total`, `hits`, `timeline` and `wrong`.
    pub fn choose(&mut self, all: &[Line]) {
        let found = self.search_in(all);
        let gone_to = self.current();
        let part = self.part.map(|i| margo_log::PARTS[i]);
        self.shown.clear();
        self.hits.clear();
        self.counts = [0; 3];
        self.total = 0;
        // The time line keeps the rows of the other parts, to go on to them.
        let mut marks = Vec::new();
        for (i, line) in all.iter().enumerate() {
            let shown = self.show.has(line.level);
            let found = found.as_ref().map(|f| f[i]);
            if shown {
                marks.push((line, found != Some(false)))
            }
            if part.is_some_and(|p| line.part != p) {
                continue;
            }
            self.total += usize::from(shown);
            if self.mode == Mode::Filter && found == Some(false) {
                continue;
            }
            for (count, show) in self.counts.iter_mut().zip(Show::ALL) {
                *count += usize::from(show.has(line.level))
            }
            if !shown {
                continue;
            }
            if self.mode == Mode::Highlight && found == Some(true) {
                self.hits.push(line.number)
            }
            self.shown.push(line.clone())
        }
        self.timeline = Timeline::new(&marks, self.span);
        self.hit = gone_to.and_then(|n| self.hits.iter().position(|h| *h == n))
    }

    /// The chosen line, while it is shown.
    pub fn selected(&self) -> Option<&Line> {
        let chosen = self.chosen?;
        self.shown.iter().rev().find(|l| l.number == chosen)
    }

    pub fn deselect(&mut self) {
        self.chosen = None;
        self.hit = None
    }

    /// Chooses a line. The way to the next match goes on from it, if it is one.
    pub fn select(&mut self, number: u64) {
        self.chosen = Some(number);
        self.hit = self.hits.iter().position(|h| *h == number)
    }

    /// Whether each line matches the search, or else the last one that worked. None without any.
    fn search_in(&mut self, all: &[Line]) -> Option<Vec<bool>> {
        match pattern(&self.search.text, self.regex) {
            Ok(None) => {
                self.worked = None;
                self.wrong = None
            }
            Ok(Some(p)) => {
                if self.slow.as_deref() != Some(p.as_str()) {
                    if let Some(found) = matching(&p, all) {
                        self.worked = Some(p);
                        self.wrong = None;
                        return Some(found);
                    }
                    self.slow = Some(p.as_str().into())
                }
                self.wrong = Some(t!("profiles-regex-too-hard").into())
            }
            Err(why) => self.wrong = Some(why),
        }
        matching(self.worked.as_ref()?, all)
    }

    /// Selects a line that is brought into view.
    pub fn go(&mut self, number: u64) {
        self.select(number);
        self.page.lines_folded = false;
        self.follow = false;
        self.gone = true
    }

    /// The line after the selected one, or before it with -1. Without any it is the newest.
    pub fn along(&mut self, by: isize) -> Option<u64> {
        let now = self.selected().map(|l| l.number);
        let at = now.and_then(|n| self.shown.iter().position(|l| l.number == n));
        let next = match at {
            Some(at) => self.shown.get(at.checked_add_signed(by)?)?,
            None => self.shown.last()?,
        };
        let number = next.number;
        self.go(number);
        Some(number)
    }

    /// The number of the line that was gone to.
    pub fn current(&self) -> Option<u64> {
        self.hits.get(self.hit?).copied()
    }

    /// The next line to go to, around the ends.
    pub fn step(&mut self, back: bool) -> Option<u64> {
        let last = self.hits.len().checked_sub(1)?;
        self.hit = Some(match (self.hit, back) {
            (None | Some(0), true) => last,
            (Some(i), true) => i - 1,
            (Some(i), false) if i < last => i + 1,
            (_, false) => 0,
        });
        let number = self.current()?;
        self.go(number);
        Some(number)
    }

    /// What the lines of the page are marked with.
    pub fn marked(&self) -> Option<&Regex> {
        self.worked.as_ref()
    }

    /// Another number whenever the log is another.
    fn version(&self) -> u64 {
        match &self.made {
            Some(lines) => lines.len() as u64,
            None => margo_log::version(),
        }
    }

    fn seeing(&self) -> Seen {
        Seen {
            version: self.version(),
            show: self.show,
            part: self.part,
            search: self.search.text.clone(),
            mode: self.mode,
            regex: self.regex,
            span: self.span,
        }
    }

    /// Reads the log again when it or a choice changed, while its page is open. Says whether
    /// there is something new to draw.
    pub fn read(&mut self, open: bool) -> bool {
        let over = self.copied.take_if(|told| told.at.elapsed() >= COPIED);
        let told = over.is_some();
        if let Some(over) = over {
            self.faded = Some(Told::now(over.what, over.rows))
        }
        if !open {
            if self.seen.is_some() {
                self.close()
            }
            return told && self.report;
        }
        let now = self.seeing();
        if self.seen.as_ref() == Some(&now) {
            return told;
        }
        self.seen = Some(now);
        let lines = self.lines();
        self.choose(&lines);
        true
    }

    /// Lets go of the lines. What was chosen stays for the next time.
    fn close(&mut self) {
        *self = Self {
            show: self.show,
            part: self.part,
            search: std::mem::take(&mut self.search),
            mode: self.mode,
            regex: self.regex,
            span: self.span,
            page: self.page,
            made: self.made.take(),
            ..Default::default()
        }
    }
}

/// An expression for the search. None when it is empty.
pub fn pattern(search: &str, regex: bool) -> Result<Option<Regex>, String> {
    if search.is_empty() {
        return Ok(None);
    }
    if regex {
        compiled(search).map(Some)
    } else {
        compiled(&regex::escape(search)).map(Some)
    }
}

/// Where a text matches, without empty matches.
pub fn marks(pattern: &Regex, text: &str) -> Vec<Range<usize>> {
    let found = pattern.find_iter(text).map(|m| m.range());
    found.filter(|r| !r.is_empty()).collect()
}

/// Whether each line matches in its part or text. None when that takes too long.
fn matching(pattern: &Regex, all: &[Line]) -> Option<Vec<bool>> {
    let start = Instant::now();
    let any = |text| pattern.find_iter(text).any(|m| !m.is_empty());
    let mut found = Vec::with_capacity(all.len());
    for line in all {
        if start.elapsed() > PATIENCE {
            return None;
        }
        found.push(any(&*line.part) || any(&*line.text))
    }
    Some(found)
}

/// An expression that ignores case, or what is wrong with it.
pub fn compiled(pattern: &str) -> Result<Regex, String> {
    if pattern.len() > 1024 {
        return Err(t!("profiles-regex-too-long").into());
    }
    // Reuse compiled expressions as the editor redraws and active rules are polled.
    thread_local! {static CACHE:std::cell::RefCell<std::collections::BTreeMap<String,Result<Regex,String>>>=Default::default();}
    CACHE.with_borrow_mut(|cache| {
        // More than anybody has rules. With fewer, each look at them would compile all again.
        if cache.len() >= 256 && !cache.contains_key(pattern) {
            cache.clear()
        }
        cache
            .entry(pattern.to_owned())
            .or_insert_with(|| {
                regex::RegexBuilder::new(pattern)
                    .case_insensitive(true)
                    .size_limit(1024 * 1024)
                    .build()
                    .map_err(|e| {
                        let msg = e.to_string();
                        if msg.contains("unclosed group") {
                            t!("profiles-regex-open-group").into()
                        } else if msg.contains("unclosed character class") {
                            t!("profiles-regex-open-set").into()
                        } else if msg.contains("unopened group") {
                            t!("profiles-regex-extra").into()
                        } else if msg.contains("repetition operator missing") {
                            t!("profiles-regex-nothing-to-repeat").into()
                        } else if msg.contains("size limit") {
                            t!("profiles-regex-too-hard").into()
                        } else {
                            msg.lines()
                                .last()
                                .unwrap_or(t!("profiles-regex-wrong"))
                                .trim_start_matches("error: ")
                                .to_owned()
                        }
                    })
            })
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(texts: &[&str]) -> Vec<Line> {
        let line = |(i, text): (usize, &&str)| Line {
            number: i as u64,
            time: chrono::Local::now(),
            level: Level::Info,
            part: "app".into(),
            text: (*text).into(),
            times: 1,
        };
        texts.iter().enumerate().map(line).collect()
    }

    fn search(text: &str, mode: Mode, regex: bool) -> State {
        State {
            search: rune::TextEdit::new(text),
            mode,
            regex,
            ..Default::default()
        }
    }

    fn texts(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| &*l.text).collect()
    }

    /// One line of each level, the last two about music.
    fn mixed() -> Vec<Line> {
        let mut all = made(&["Broke", "Slow", "Started", "Details"]);
        let levels = [Level::Error, Level::Warning, Level::Info, Level::Debug];
        for (line, level) in all.iter_mut().zip(levels) {
            line.level = level;
        }
        for line in &mut all[2..] {
            line.part = "music".into();
        }
        all
    }

    #[test]
    fn details_are_hidden_at_first() {
        let mut s = State::default();
        s.choose(&mixed());
        assert_eq!(texts(&s.shown), ["Broke", "Slow", "Started"]);
        assert_eq!(s.counts, [2, 3, 4]);
    }

    #[test]
    fn counts_do_not_depend_on_the_levels_that_are_shown() {
        let all = mixed();
        let mut s = State {
            show: Show::Problems,
            ..Default::default()
        };
        s.choose(&all);
        assert_eq!(texts(&s.shown), ["Broke", "Slow"]);
        assert_eq!(s.counts, [2, 3, 4]);
        s.part = margo_log::PARTS.iter().position(|p| *p == "music");
        s.choose(&all);
        assert!(s.shown.is_empty());
        assert_eq!(s.counts, [0, 1, 2]);
        s.search = rune::TextEdit::new("started");
        s.choose(&all);
        assert_eq!(s.counts, [0, 1, 1]);
        s.mode = Mode::Highlight;
        s.choose(&all);
        assert_eq!(s.counts, [0, 1, 2]);
    }

    #[test]
    fn a_line_is_selected_while_it_is_shown() {
        let all = mixed();
        let mut s = State::default();
        s.choose(&all);
        assert_eq!(s.selected(), None);
        s.select(2);
        assert_eq!(s.selected().unwrap().text, "Started");
        s.show = Show::Problems;
        s.choose(&all);
        assert_eq!(s.selected(), None);
        s.show = Show::Info;
        s.choose(&all);
        assert!(s.selected().is_some());
        s.deselect();
        assert_eq!(s.selected(), None);
    }

    #[test]
    fn going_to_a_line_opens_the_lines() {
        let page = Page {
            lines_folded: true,
            ..Default::default()
        };
        let mut s = State::new(page);
        s.choose(&mixed());
        s.select(1);
        assert!(s.page.lines_folded);
        s.go(1);
        assert!(!s.page.lines_folded);
    }

    #[test]
    fn the_time_line_keeps_the_rows_of_other_parts() {
        let mut s = search("started", Mode::Filter, false);
        s.part = margo_log::PARTS.iter().position(|p| *p == "music");
        s.choose(&mixed());
        assert_eq!((s.shown.len(), s.total), (1, 1));
        let lanes = &s.timeline.as_ref().unwrap().lanes;
        let found: Vec<_> = lanes.iter().map(|l| (l.part, l.marks[0].found)).collect();
        assert_eq!(found.len(), 2);
        assert!(
            found
                .iter()
                .all(|(part, found)| *found == (Some(*part) == s.part))
        );
    }

    #[test]
    fn going_along_the_lines_ends_at_both_ends() {
        let mut s = State::default();
        assert_eq!(s.along(1), None);
        s.choose(&made(&["One", "Two"]));
        assert_eq!(s.along(-1), Some(1), "from the newest");
        assert_eq!((s.along(-1), s.along(-1)), (Some(0), None));
        assert!(!s.follow);
        assert_eq!(s.along(1), Some(1));
    }

    #[test]
    fn stepping_goes_on_from_the_chosen_line() {
        let all = made(&["One x", "Two", "Three x", "Four x"]);
        let mut s = search("x", Mode::Highlight, false);
        s.choose(&all);
        s.select(2);
        assert_eq!(s.step(false), Some(3));
        assert_eq!(s.chosen, Some(3));
    }

    #[test]
    fn search_ignores_case_and_looks_in_part_and_text() {
        let all = mixed();
        for (text, expected) in [("BROKE", "Broke"), ("Music", "Started")] {
            let mut s = search(text, Mode::Filter, false);
            s.choose(&all);
            assert_eq!(texts(&s.shown), [expected], "{text}");
        }
    }

    #[test]
    fn filter_leaves_lines_out_and_highlight_keeps_them() {
        let all = made(&["Lost the display", "Weather is back", "Display found"]);
        let mut s = search("display", Mode::Filter, false);
        s.choose(&all);
        assert_eq!(texts(&s.shown), ["Lost the display", "Display found"]);
        s.mode = Mode::Highlight;
        s.choose(&all);
        assert_eq!((s.shown.len(), s.hits.len()), (3, 2));
        let first = s.step(false);
        assert_ne!(first, s.step(false));
        assert_eq!(first, s.step(false), "around the end");
        assert_eq!(s.step(true), Some(2), "around the start");
    }

    #[test]
    fn the_match_gone_to_stays_until_its_line_is_dropped() {
        let mut all = made(&["One x", "Two x", "Three x"]);
        let mut s = search("x", Mode::Highlight, false);
        s.choose(&all);
        s.step(false);
        assert_eq!(s.step(false), Some(1));
        all.remove(0);
        s.choose(&all);
        assert_eq!((s.hit, &*s.hits), (Some(0), &[1, 2][..]));
        all.remove(0);
        s.choose(&all);
        assert_eq!(s.hit, None);
    }

    #[test]
    fn an_expression_is_only_one_when_asked() {
        let all = made(&["Error 404", "Error 500", "a.c (x)"]);
        let mut s = search(r"error \d0\d", Mode::Filter, true);
        s.choose(&all);
        assert_eq!(texts(&s.shown), ["Error 404", "Error 500"]);
        let mut s = search("a.c (", Mode::Filter, false);
        s.choose(&all);
        assert_eq!(texts(&s.shown), ["a.c (x)"]);
    }

    #[test]
    fn a_half_typed_expression_keeps_the_last_result() {
        let all = made(&["Lost the display", "Weather is back"]);
        let mut s = search("lost", Mode::Filter, true);
        s.choose(&all);
        s.search = rune::TextEdit::new("lost(");
        s.choose(&all);
        assert!(s.wrong.is_some());
        assert_eq!(texts(&s.shown), ["Lost the display"]);
    }

    #[test]
    fn an_empty_match_marks_nothing() {
        let p = pattern("x*", true).unwrap().unwrap();
        assert!(marks(&p, "æøå").is_empty());
        assert_eq!(marks(&p, "æxx"), std::slice::from_ref(&(2..4)));
    }

    #[test]
    fn an_expression_that_takes_too_long_is_given_up() {
        let text = "a".repeat(2000);
        let all = made(&vec![&*text; 4000]);
        // Every empty match looks through the rest of the line.
        let mut s = search("(.*b)?", Mode::Highlight, true);
        let start = Instant::now();
        s.choose(&all);
        assert!(start.elapsed() < Duration::from_secs(5));
        assert!(s.wrong.is_some() && s.hits.is_empty());
        assert_eq!(s.shown.len(), 4000);
        s.search = rune::TextEdit::new("a+");
        s.choose(&all);
        assert!(s.wrong.is_none());
        assert_eq!(s.hits.len(), 4000);
    }

    #[test]
    fn an_expression_that_is_too_large_says_so() {
        let wrong = pattern(r"(\w{1,90}\W?){1,9}", true).unwrap_err();
        assert_eq!(wrong, t!("profiles-regex-too-hard"));
    }
}
