//! What happened while Margo ran: the newest lines in memory and in a small file, without
//! private things. Every thread may write, and nothing here panics or fills the disk.
use chrono::{DateTime, Local, TimeDelta};
use std::{
    borrow::Cow,
    cell::Cell,
    collections::{BTreeMap, HashMap, VecDeque},
    io,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex, PoisonError},
};

mod clean;
mod file;
pub mod report;
#[cfg(test)]
mod tests;

pub use clean::clean;
use file::Failure;
pub use file::append;

/// Lines kept in memory.
const LINES: usize = 4000;
/// Bytes in each of `margo.log` and `margo.old.log`. Less than 1 MiB, as a second Margo may write
/// at the same moment, and the folder stays under 2 MiB even then.
const FILE_LIMIT: u64 = 960 * 1024;
/// Letters in one line.
const LINE_LIMIT: usize = 2000;
/// Lines that each part may write in a minute.
const A_MINUTE: usize = 120;
/// And in each minute after one in which it wrote that many, until it writes fewer than this.
const SLOWED: usize = 10;
/// Letters of a panic message that are looked at.
const ROUGH: usize = 8 * LINE_LIMIT;

/// The first word of a line in the file, in the order of the page.
pub const PARTS: [&str; 9] = [
    "app",
    "displays",
    "music",
    "media",
    "sensors",
    "weather",
    "connections",
    "updates",
    "guard",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Warning,
    Info,
    Debug,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub number: u64,
    pub time: DateTime<Local>,
    pub level: Level,
    pub part: Cow<'static, str>,
    pub text: String,
    pub times: u32,
}

/// How much one part has written in its minute.
struct Pace {
    start: DateTime<Local>,
    lines: usize,
    left_out: usize,
    slowed: bool,
}

impl Pace {
    /// Lines that may be written in this minute.
    fn limit(&self) -> usize {
        if self.slowed { SLOWED } else { A_MINUTE }
    }
}

#[derive(Default)]
struct Book {
    lines: VecDeque<Line>,
    /// `margo.log`. None before `open`, and once its limit cannot be kept.
    file: Option<PathBuf>,
    /// The folder that was opened.
    folder: Option<PathBuf>,
    /// Whether the last write failed, which is said once.
    failing: bool,
    next: u64,
    version: u64,
    /// Whether the newest line is from this run with nothing left out after it, so that the same
    /// again only counts.
    repeatable: bool,
    paces: HashMap<&'static str, Pace>,
}

impl Book {
    fn add(&mut self, level: Level, part: &'static str, text: &str) {
        self.add_at(Local::now(), level, part, text);
    }

    fn add_at(&mut self, time: DateTime<Local>, level: Level, part: &'static str, text: &str) {
        let text = cut(clean(&text.replace('\r', "")).trim_end(), LINE_LIMIT);
        let dropping = self.paces.get(part).is_some_and(|p| p.left_out > 0);
        if self.repeatable
            && !dropping
            && let Some(last) = self.lines.back_mut()
            && last.level == level
            && last.part == part
            && last.text == text
        {
            last.times = last.times.saturating_add(1);
            self.version += 1;
            return;
        }
        let pace = self.paces.entry(part).or_insert(Pace {
            start: time,
            lines: 0,
            left_out: 0,
            slowed: false,
        });
        let mut left_out = 0;
        // Either way, as the clock may be set back.
        let since = (time - pace.start).abs();
        if since >= TimeDelta::minutes(1) {
            // After two, a whole minute had nothing in it.
            pace.slowed = pace.lines >= pace.limit() && since < TimeDelta::minutes(2);
            left_out = std::mem::take(&mut pace.left_out);
            pace.start = time;
            pace.lines = 0;
        }
        if pace.lines >= pace.limit() {
            pace.left_out += 1;
            self.end_repeats();
            return;
        }
        pace.lines += 1;
        if left_out > 0 {
            let note = format!("{left_out} more lines were left out");
            self.push(time, Level::Warning, part, note);
        }
        self.push(time, level, part, text);
    }

    fn push(&mut self, time: DateTime<Local>, level: Level, part: &'static str, text: String) {
        self.end_repeats();
        let mut line = Line {
            number: 0,
            time,
            level,
            part: Cow::Borrowed(part),
            text,
            times: 1,
        };
        // Written before it is kept, so that a note about the file stands before it.
        self.write_line(&file::entry(&line));
        line.number = self.next;
        self.keep(line);
        self.repeatable = true;
    }

    fn keep(&mut self, line: Line) {
        self.next += 1;
        self.version += 1;
        self.lines.push_back(line);
        self.make_room();
    }

    /// Drops the oldest lines of the parts that have the most, so that one that keeps failing
    /// does not push out the others.
    fn make_room(&mut self) {
        let excess = self.lines.len().saturating_sub(LINES);
        if excess == 0 {
            return;
        }
        // For each part how many lines it has, and how many of them go.
        let mut parts = BTreeMap::<&str, (usize, usize)>::new();
        for line in &self.lines {
            parts.entry(&line.part).or_default().0 += 1;
        }
        for _ in 0..excess {
            if let Some(most) = parts.values_mut().max_by_key(|p| p.0 - p.1) {
                most.1 += 1;
            }
        }
        let mut go: BTreeMap<String, usize> = parts
            .into_iter()
            .map(|(part, (_, go))| (part.to_owned(), go))
            .collect();
        self.lines.retain(|line| match go.get_mut(&*line.part) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        });
    }

    /// A repeated line was written once. Its count follows when something else does.
    fn end_repeats(&mut self) {
        let times = self.lines.back().map_or(1, |l| l.times);
        if std::mem::take(&mut self.repeatable) && times > 1 {
            self.write_line(&file::count(times));
        }
    }

    /// All writing goes through here.
    fn write_line(&mut self, line: &str) {
        let Some(file) = &self.file else {
            return;
        };
        match file::add(file, line, FILE_LIMIT) {
            Ok(()) => self.failing = false,
            Err(Failure::Limit(error)) => {
                self.file = None;
                self.note(&format!(
                    "The log is no longer written to its file: {error}"
                ));
            }
            Err(Failure::Write(error)) => {
                if !std::mem::replace(&mut self.failing, true) {
                    self.note(&format!("Cannot write the log to its file: {error}"));
                }
            }
        }
    }

    /// A line about the log itself, only in memory.
    fn note(&mut self, text: &str) {
        self.keep(Line {
            number: self.next,
            time: Local::now(),
            level: Level::Warning,
            part: Cow::Borrowed("app"),
            text: clean(text),
            times: 1,
        });
        self.repeatable = false;
    }

    fn open(&mut self, folder: &Path) -> io::Result<()> {
        // All lines are there already, and would come a second time.
        if self.folder.as_deref() == Some(folder) {
            return Ok(());
        }
        std::fs::create_dir_all(folder)?;
        let files = ["margo.old.log", "margo.log"].map(|name| folder.join(name));
        let mut read = Vec::new();
        let mut half = false;
        for file in &files {
            let bytes = file::tail(file, FILE_LIMIT).unwrap_or_default();
            half = bytes.last().is_some_and(|&b| b != b'\n');
            read.extend(file::parse(&bytes));
        }
        // Lines from before there was a file.
        let mine = std::mem::take(&mut self.lines);
        self.repeatable &= !mine.is_empty();
        let new = mine.len();
        self.lines = read.into_iter().chain(mine).collect();
        for line in &mut self.lines {
            line.number = self.next;
            self.next += 1;
        }
        let first_new = self.next - new as u64;
        self.make_room();
        self.version += 1;
        // Before anything is written, so that the folder is never over its limit for long.
        for file in &files {
            file::shrink(file, FILE_LIMIT)?;
        }
        let [_, file] = files;
        self.file = Some(file);
        self.folder = Some(folder.to_owned());
        // A crash may have left half a line.
        if half {
            self.write_line("");
        }
        let entries: Vec<_> = self
            .lines
            .iter()
            .filter(|l| l.number >= first_new)
            .map(file::entry)
            .collect();
        for entry in entries {
            self.write_line(&entry);
        }
        Ok(())
    }

    fn lines(&self) -> Vec<Line> {
        self.lines.iter().cloned().collect()
    }
}

fn cut(text: &str, letters: usize) -> String {
    match text.char_indices().nth(letters) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

static BOOK: LazyLock<Mutex<Book>> = LazyLock::new(Mutex::default);

thread_local! {
    /// Whether this thread is in the book already.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

struct Leave;

impl Drop for Leave {
    fn drop(&mut self) {
        INSIDE.set(false);
    }
}

/// None for a call from inside another, as from a panic hook when the log itself panicked.
/// Waiting for the lock would then never end.
fn with<T>(f: impl FnOnce(&mut Book) -> T) -> Option<T> {
    if INSIDE.try_with(|inside| inside.replace(true)).ok()? {
        return None;
    }
    let _leave = Leave;
    let mut book = BOOK.lock().unwrap_or_else(PoisonError::into_inner);
    Some(f(&mut book))
}

pub fn error(part: &'static str, text: impl AsRef<str>) {
    with(|book| book.add(Level::Error, part, text.as_ref()));
}

pub fn warning(part: &'static str, text: impl AsRef<str>) {
    with(|book| book.add(Level::Warning, part, text.as_ref()));
}

pub fn info(part: &'static str, text: impl AsRef<str>) {
    with(|book| book.add(Level::Info, part, text.as_ref()));
}

pub fn debug(part: &'static str, text: impl AsRef<str>) {
    with(|book| book.add(Level::Debug, part, text.as_ref()));
}

/// Reads the lines from before, then writes to this folder too. Nothing happens when it is open
/// already.
pub fn open(folder: &Path) -> io::Result<()> {
    with(|book| book.open(folder)).unwrap_or(Ok(()))
}

/// Oldest first.
pub fn lines() -> Vec<Line> {
    with(|book| book.lines()).unwrap_or_default()
}

/// Changes with every change.
pub fn version() -> u64 {
    with(|book| book.version).unwrap_or_default()
}

/// The newest whole lines that fit in `limit` letters, as in the file, and how many rows of
/// text that is.
pub fn share(lines: &[Line], limit: usize) -> (String, usize) {
    let mut size = 0;
    let mut kept: Vec<_> = lines
        .iter()
        .rev()
        .map(|line| file::entry(line) + "\n")
        .take_while(|entry| {
            size += entry.chars().count();
            size <= limit
        })
        .collect();
    kept.reverse();
    let text = kept.concat();
    let rows = text.lines().count();
    (text, rows)
}

/// A panic message without private things, short enough that the place still fits in the line.
fn panic_text(message: &str) -> String {
    // Cleaned before it is cut, or the cut could leave half an address that no rule knows. A
    // huge one is first cut roughly, between two words.
    let rough = match message.char_indices().nth(ROUGH) {
        Some((end, _)) => {
            let head = &message[..end];
            &head[..head.rfind(char::is_whitespace).unwrap_or(end)]
        }
        None => message,
    };
    cut(&clean(rough), LINE_LIMIT - 200)
}

/// The last three parts of a file, which say enough and name nobody.
fn place(file: &str, line: u32) -> String {
    let mut parts: Vec<_> = file.rsplit(['/', '\\']).take(3).collect();
    parts.reverse();
    format!("{}:{line}", parts.join("/"))
}

/// Logs every panic, then goes on as before.
pub fn catch_panics() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let payload = panic.payload();
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
            .unwrap_or("Panic");
        let at = panic
            .location()
            .map(|l| format!("\nat {}", place(l.file(), l.line())))
            .unwrap_or_default();
        // Cleaned inside, where a panic of the cleaning itself cannot come back to it.
        with(|book| book.add(Level::Error, "app", &(panic_text(message) + &at)));
        before(panic);
    }));
}
