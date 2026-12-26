//! The files on disk, which never grow past their limit, and how a line looks in them.
use crate::{Level, Line};
use chrono::{Local, NaiveDateTime};
use std::{
    borrow::Cow,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

const TIME: &str = "%Y-%m-%d %H:%M:%S%.3f";

/// How long a time written like `TIME` is.
const TIME_LENGTH: usize = 23;

const LEVELS: [(Level, &str); 4] = [
    (Level::Error, "ERROR"),
    (Level::Warning, "WARN"),
    (Level::Info, "INFO"),
    (Level::Debug, "DEBUG"),
];

/// Why a line was not written.
pub(crate) enum Failure {
    /// The file cannot be kept within its limit.
    Limit(io::Error),
    /// Something that may pass, as a full disk or a folder that is away.
    Write(io::Error),
}

/// Adds a line. A file that would pass the limit becomes the one `.old` file first.
pub fn append(file: &Path, line: &str, limit: u64) -> io::Result<()> {
    add(file, line, limit).map_err(|(Failure::Limit(e) | Failure::Write(e))| e)
}

pub(crate) fn add(file: &Path, line: &str, limit: u64) -> Result<(), Failure> {
    let size = line.len() as u64 + 1;
    if size > limit {
        let message = "a line longer than its file may be";
        let error = io::Error::new(io::ErrorKind::InvalidInput, message);
        return Err(Failure::Write(error));
    }
    // A file that is too large already must not live on as the old one.
    shrink(file, limit).map_err(Failure::Limit)?;
    if length(file).map_err(Failure::Write)? + size > limit {
        let old = match file.extension() {
            Some(end) => file.with_extension(format!("old.{}", end.to_string_lossy())),
            None => file.with_extension("old"),
        };
        if fs::rename(file, old).is_err() {
            File::create(file).map_err(Failure::Limit)?;
        }
    }
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()))
        .map_err(Failure::Write)
}

/// 0 for a file that is not there.
fn length(file: &Path) -> io::Result<u64> {
    match fs::metadata(file) {
        Ok(found) => Ok(found.len()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}

/// The whole lines in the last `limit` bytes.
pub(crate) fn tail(file: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(file)?;
    let start = file.metadata()?.len().saturating_sub(limit);
    file.seek(SeekFrom::Start(start))?;
    let mut kept = Vec::new();
    file.take(limit).read_to_end(&mut kept)?;
    if start > 0 {
        let first = kept.iter().position(|&b| b == b'\n');
        kept.drain(..first.map_or(kept.len(), |i| i + 1));
    }
    Ok(kept)
}

/// Keeps only the newest part of a file that is larger than the limit, or removes it. An error
/// means that it is still too large.
pub(crate) fn shrink(file: &Path, limit: u64) -> io::Result<()> {
    if length(file)? <= limit {
        return Ok(());
    }
    // In place, so that no other file appears beside it.
    tail(file, limit)
        .and_then(|kept| {
            let mut file = OpenOptions::new().write(true).truncate(true).open(file)?;
            file.write_all(&kept)
        })
        .or_else(|_| fs::remove_file(file))
}

/// A line as the file has it, without the last line break.
pub(crate) fn entry(line: &Line) -> String {
    let level = LEVELS
        .iter()
        .find(|l| l.0 == line.level)
        .map_or("", |l| l.1);
    let time = line.time.format(TIME);
    let text = line.text.replace('\n', "\n    ");
    let mut entry = format!("{time} {level:<5}  {}  {text}", line.part);
    if line.times > 1 {
        entry.push('\n');
        entry.push_str(&count(line.times));
    }
    entry
}

/// Follows a line that happened more than once.
pub(crate) fn count(times: u32) -> String {
    format!("({times} times)")
}

/// The lines of a file, without their numbers. What is half or broken is left out.
pub(crate) fn parse(bytes: &[u8]) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    // Whether what follows belongs to the last line.
    let mut open = false;
    for row in String::from_utf8_lossy(bytes).lines() {
        let last = lines.last_mut().filter(|_| open);
        if let Some(more) = row.strip_prefix("    ") {
            if let Some(last) = last {
                last.text.push('\n');
                last.text.push_str(more);
            }
        } else if let Some(times) = times(row) {
            if let Some(last) = last {
                last.times = times;
            }
        } else if let Some(line) = head(row) {
            lines.push(line);
            open = true;
        } else {
            open = false;
        }
    }
    lines
}

fn times(row: &str) -> Option<u32> {
    let number = row.strip_prefix('(')?.strip_suffix(" times)")?;
    number.parse().ok()
}

/// The first row of a line.
fn head(row: &str) -> Option<Line> {
    let (time, rest) = row.split_at_checked(TIME_LENGTH)?;
    let time = NaiveDateTime::parse_from_str(time, TIME).ok()?;
    let (level, rest) = rest.strip_prefix(' ')?.split_once(' ')?;
    let (part, text) = rest.trim_start().split_once("  ")?;
    Some(Line {
        number: 0,
        time: time.and_local_timezone(Local).earliest()?,
        level: LEVELS.iter().find(|l| l.1 == level)?.0,
        part: Cow::Owned(part.to_owned()),
        text: text.to_owned(),
        times: 1,
    })
}
