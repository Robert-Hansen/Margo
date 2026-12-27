pub mod discord;

pub use discord::APP_ID as DISCORD_APP;

use margo_platform::{language, t};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

// Plays a folder of files instead of YouTube Music.
pub fn local_folder() -> Option<&'static std::path::Path> {
    static PATH: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let mut args = std::env::args_os().skip(1);
        args.find(|v| v == "--music-folder")?;
        Some(
            args.next()
                // The app moves to its settings folder later.
                .and_then(|v| std::path::absolute(v).ok())
                .unwrap_or_default(),
        )
    })
    .as_deref()
}

/// Letters of one line of the player in the log.
const LETTERS: usize = 500;

/// Logs what the player says went wrong, up to the end. A pipe that nobody reads gets full, and
/// then the player would wait forever.
fn note(part: &'static str, mut from: impl BufRead) {
    // Room for private things to be found whole, before the line is cut.
    let room = 4 * LETTERS;
    let mut line = Vec::new();
    loop {
        line.clear();
        let mut start = from.by_ref().take(room as u64);
        if !matches!(start.read_until(b'\n', &mut line), Ok(1..)) {
            return;
        }
        if line.len() == room && !line.ends_with(b"\n") {
            // The cut may have left half an address, which nothing would find any more.
            let words = line.iter().rposition(u8::is_ascii_whitespace);
            line.truncate(words.unwrap_or(0));
            if from.skip_until(b'\n').is_err() {
                return;
            }
        }
        let text = margo_log::clean(String::from_utf8_lossy(&line).trim());
        if !text.is_empty() {
            margo_log::error(part, text.chars().take(LETTERS).collect::<String>())
        }
    }
}

/// How often a player that stops by itself is started again.
pub const LAUNCHES: u8 = 5;

/// Whether it ran long enough that stopping was not a problem with starting.
pub fn stayed(started: Option<std::time::Instant>) -> bool {
    started.is_some_and(|at| at.elapsed() > std::time::Duration::from_mins(1))
}

pub struct Engine {
    pub input: ChildStdin,
    pub events: Receiver<Value>,
}

impl Engine {
    pub fn start() -> std::io::Result<Self> {
        if let Some(dir) = local_folder() {
            if !dir.is_dir() {
                return Err(std::io::Error::other(t!("music-invalid-folder")));
            }
            Self::launch("music", [dir.canonicalize()?])
        } else {
            Self::launch("music", ["--online"])
        }
    }

    /// Start the player beside this program. It stops when this is dropped. What goes wrong
    /// there is logged under `part`.
    pub fn launch(
        part: &'static str,
        args: impl IntoIterator<Item = impl AsRef<std::ffi::OsStr>>,
    ) -> std::io::Result<Self> {
        let exe = std::env::current_exe()?
            .with_file_name(format!("margo-player{}", std::env::consts::EXE_SUFFIX));
        let mut cmd = Command::new(exe);
        cmd.args(args).env(language::VARIABLE, language::current());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;

            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take().unwrap();
        let out = child.stdout.take().unwrap();
        let errors = child.stderr.take().unwrap();
        std::thread::spawn(move || note(part, BufReader::new(errors)));
        let (tx, events) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(v) = serde_json::from_str(&line)
                    && tx.send(v).is_err()
                {
                    break;
                }
            }
            let _ = child.wait();
            let _ = tx.send(Value::Null);
        });
        Ok(Self { input, events })
    }
}

pub fn decode_art(v: &Value, size: u32) -> Option<rune::Pixels> {
    decode_picture(v, size, size)
}

/// The same for a picture of any shape.
pub fn decode_picture(v: &Value, w: u32, h: u32) -> Option<rune::Pixels> {
    let encoded = v["cover"]
        .as_str()
        .filter(|x| x.len() == (w * h * 8) as usize && x.is_ascii())?;
    let rgba: Result<Vec<_>, _> = (0..encoded.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&encoded[i..i + 2], 16))
        .collect();
    Some(rune::Pixels::from_rgba(w, h, rgba.ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_player_says_is_logged() {
        let long = "many words ".repeat(100_000 / 11);
        let said = [
            b"\xFF\xFE no text\n\r\n".as_slice(),
            long.as_bytes(),
            b"\nafter a long line\r\nwithout an end",
        ]
        .concat();
        note("music", said.as_slice());
        let lines: Vec<_> = margo_log::lines()
            .into_iter()
            .filter(|l| l.part == "music" && l.level == margo_log::Level::Error)
            .map(|l| l.text)
            .collect();
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[0].ends_with(" no text"));
        assert!(lines[1].starts_with("many words many"));
        assert!((490..=LETTERS).contains(&lines[1].chars().count()));
        assert_eq!(lines[2..], ["after a long line", "without an end"]);
    }

    #[test]
    fn half_an_address_is_not_logged() {
        // The link gets short, so what stands at the cut would be in the log.
        for link in 4 * LETTERS - 45..4 * LETTERS {
            let link = format!("https://x.example/{}", "a".repeat(link - 18));
            let said = format!("Lost {link} someone@example.com and more\n");
            note("connections", said.as_bytes());
        }
        let lines = margo_log::lines().into_iter();
        let lines: Vec<_> = lines.filter(|l| l.part == "connections").collect();
        assert!(!lines.is_empty());
        for line in lines {
            assert!(!line.text.contains("some"), "{}", line.text);
        }
    }
}
