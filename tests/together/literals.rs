//! Every text that people see belongs in `locales`, so that it can be translated.
use std::{fs, path::Path};

/// These show their text or read it aloud.
const SHOWN: &str = "label fitted text button icon_button setting section muted body group title \
     field placeholder help tooltip done failed small big head";
/// Names that are the same in every language.
const NAMES: [&str; 10] = [
    "Margo",
    "Discord",
    "YouTube Music",
    "YouTube",
    "OBS",
    "Twitch",
    "UniFi",
    "Philips Hue",
    "Home Assistant",
    "https://",
];
/// Files with made-up data.
const SKIPPED: [&str; 4] = ["tests.rs", "shows.rs", "samples.rs", "previews.rs"];
/// A comment above a text that starts like this lets it stay in the code, and says why.
const KEPT: &str = "// Not translated:";

/// The strings of a line, each with what stands before it.
fn strings(line: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    let mut start = None;
    let mut last = ' ';
    for (i, c) in line.char_indices() {
        match start {
            None if c == '"' && last != '\'' => start = Some(i),
            None if c == '/' && last == '/' => break,
            Some(from) if c == '"' && last != '\\' => {
                found.push((&line[..from], &line[from + 1..i]));
                start = None
            }
            _ => {}
        }
        last = if last == '\\' && c == '\\' { ' ' } else { c };
    }
    found
}

/// What is left of a string without the values that `format!` fills in.
fn words(text: &str) -> String {
    let mut depth = 0;
    let outside = |c: &char| {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => return depth == 0,
        }
        false
    };
    text.chars().filter(outside).collect()
}

/// Whether what stands before a string shows it: a call, or the message at the bottom.
fn shows(before: &str) -> bool {
    let before = before.trim_end_matches(['&', ' ']);
    let before = before.strip_suffix("format!(").unwrap_or(before).trim_end();
    if before.ends_with("status =") {
        return true;
    }
    let call = before.strip_suffix('(').unwrap_or_default();
    let call = call
        .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
        .next();
    call.is_some_and(|name| SHOWN.split_whitespace().any(|s| s == name))
}

/// The numbers of the lines with a text that should be in `locales`.
fn literals(code: &str) -> Vec<usize> {
    let code = code.replace('\r', "");
    // Tests stand at the end of a file.
    let end = ["#[cfg(test)]\nmod ", "#[test]"].map(|begin| code.find(begin));
    let code = &code[..end.into_iter().flatten().min().unwrap_or(code.len())];
    let mut found = Vec::new();
    let mut above = "";
    for (i, line) in code.lines().map(str::trim).enumerate() {
        for (before, text) in strings(line) {
            let first = before.trim().is_empty();
            let text = words(text);
            let text = text.trim();
            // One small word is the name of a symbol, and a short one a unit.
            let long = text
                .split(|c: char| !c.is_alphabetic())
                .any(|w| w.chars().count() > 2);
            let read = long && text.contains(|c: char| c.is_uppercase() || c == ' ');
            if read
                && !NAMES.contains(&text)
                && !above.starts_with(KEPT)
                && shows(if first { above } else { before })
            {
                found.push(i + 1)
            }
        }
        above = line
    }
    found.dedup();
    found
}

fn look(folder: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy();
        if path.is_dir() {
            look(&path, found)
        } else if name.ends_with(".rs") && !SKIPPED.contains(&&*name) {
            for line in literals(&fs::read_to_string(&path).unwrap()) {
                found.push(format!("{}:{line}", path.display()))
            }
        }
    }
}

#[test]
fn every_text_is_in_locales() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    for folder in ["app/src", "core/src", "music/src", "themes", "ui"] {
        look(&root.join("crates").join(folder), &mut found)
    }
    assert!(
        found.is_empty(),
        "Move these texts to locales/ and use t!(\"id\"). docs/languages.md explains how:\n{}",
        found.join("\n")
    );
}

#[test]
fn finds_texts_in_the_code() {
    assert_eq!(literals("label(\"Save\", 20.)"), [1]);
    assert_eq!(literals("button(\n    \"Save\",\n)"), [2]);
    assert_eq!(literals("label(format!(\"{n} new songs\"), 20.)"), [1]);
    assert_eq!(literals("s.status = \"Could not save\".into()"), [1]);
    for fine in [
        "label(t!(\"common-save\"), 20.)",
        "label(format!(\"{n}%\"), 20.)",
        "label(\"Discord\", 20.)",
        "button(\"close\", t!(\"common-close\"))",
        "// Not translated: a sample.\nlabel(\"Save\", 20.)",
        "// label(\"Save\")",
    ] {
        assert!(literals(fine).is_empty(), "{fine}")
    }
}
