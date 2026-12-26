//! What a report says about the computer, and the link that fills in an issue on GitHub.
use super::{Level, Line, clean, share};
use std::fmt::Write;

pub const LINK_LIMIT: usize = if cfg!(windows) { 2000 } else { 7500 };
const PASTE_LIMIT: usize = 60_000;

pub struct Facts {
    pub margo: String,
    pub build: String,
    pub system: String,
    pub processor: String,
    pub graphics: String,
    pub memory: String,
    pub displays: Vec<String>,
    pub screens: usize,
    pub widgets: usize,
}

impl Facts {
    pub fn text(&self) -> String {
        let mut text = String::new();
        for (name, value) in [
            ("Margo", &self.margo),
            ("Build", &self.build),
            ("System", &self.system),
            ("Processor", &self.processor),
            ("Graphics", &self.graphics),
            ("Memory", &self.memory),
        ] {
            if !value.is_empty() {
                let _ = writeln!(text, "{name}: {}", clean(value));
            }
        }
        for (i, display) in self.displays.iter().enumerate() {
            let _ = writeln!(text, "Display {}: {display}", i + 1);
        }
        let _ = writeln!(text, "Screens: {}\nWidgets: {}", self.screens, self.widgets);
        text
    }
}

fn encode(line: &str) -> String {
    let mut encoded = String::new();
    for b in line.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            encoded.push(char::from(b));
        } else {
            let _ = write!(encoded, "%{b:02X}");
        }
    }
    encoded
}

pub fn link(repository: &str, facts: &str, errors: &str, limit: usize) -> String {
    let mut url = format!(
        "{}/issues/new?template=bug.yml",
        repository.trim_end_matches('/')
    );
    if url.len() > limit {
        return String::new();
    }
    let errors_key = "&errors=";
    for (field, lines, reserve) in [
        ("&computer=", facts, errors_key.len()),
        (errors_key, errors, 0),
    ] {
        if url.len() + field.len() + reserve > limit {
            break;
        }
        url.push_str(field);
        for line in lines.lines() {
            let line = encode(line);
            if url.len() + line.len() + 3 + reserve > limit {
                break;
            }
            url.push_str(&line);
            url.push_str("%0A");
        }
    }
    url
}

pub fn errors(lines: &[Line]) -> String {
    lines
        .iter()
        .rev()
        .filter(|line| line.level == Level::Error)
        .take(5)
        .map(|line| share(std::slice::from_ref(line), PASTE_LIMIT).0)
        .collect()
}

pub fn paste(facts: &Facts, lines: &[Line]) -> (String, usize) {
    let facts = facts.text();
    let mut text = String::new();
    let mut used = 0;
    for line in facts.lines() {
        let size = line.chars().count() + 1;
        if used + size >= PASTE_LIMIT {
            break;
        }
        text.push_str(line);
        text.push('\n');
        used += size;
    }
    text.push('\n');
    let (log, rows) = share(lines, PASTE_LIMIT - used - 1);
    text.push_str(&log);
    (text, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_whole_lines_fit_in_the_link() {
        let facts = "Display: 2560 × 720 æøå\n".repeat(200);
        for limit in [300, 2000, 7500] {
            let url = link("https://github.com/o/r", &facts, "Error & more\n", limit);
            assert!(url.len() <= limit);
            let (_, rest) = url.split_once("&computer=").unwrap();
            let (facts, _) = rest.split_once("&errors=").unwrap();
            assert!(facts.ends_with("%C3%A6%C3%B8%C3%A5%0A"));
        }
        let url = link(
            "https://github.com/o/r",
            "Margo: 0.1.0",
            "Error & more\n",
            2000,
        );
        assert!(url.ends_with("&errors=Error%20%26%20more%0A"));
    }
}
