//! An empty line above every function, method, test and type. Neither rustfmt nor Clippy has a rule for this.
use std::{fs, path::Path};

const WORDS: [&str; 6] = ["pub", "pub(crate)", "const", "async", "unsafe", "default"];

/// Whether the line begins a function, or a type or block of several lines.
fn begins(line: &str) -> bool {
    let mut words = line
        .split_whitespace()
        .skip_while(|word| WORDS.contains(word));
    match words.next() {
        // Declarations without a body may stand together.
        Some("fn") => !line.ends_with(';'),
        Some("struct" | "enum" | "union" | "trait" | "mod") => line.ends_with('{'),
        Some(word) => word.starts_with("impl") && line.ends_with('{'),
        None => false,
    }
}

/// The numbers of the lines that need an empty line above them.
fn tight(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !begins(line) {
            continue;
        }
        // Its comments and attributes belong to it.
        let top = (0..i)
            .rev()
            .find(|&i| !lines[i].starts_with("//") && !lines[i].starts_with("#["));
        if let Some(above) = top
            && lines[above].ends_with(['}', ';'])
        {
            found.push(above + 2);
        }
    }
    found
}

fn look(folder: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            look(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let lines = tight(&fs::read_to_string(&path).unwrap());
            found.extend(
                lines
                    .iter()
                    .map(|line| format!("{}:{line}", path.display())),
            );
        }
    }
}

#[test]
fn an_empty_line_above_every_function_and_type() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    look(&root.join("crates"), &mut found);
    look(&root.join("tests"), &mut found);
    assert!(
        found.is_empty(),
        "Add an empty line above:\n{}",
        found.join("\n")
    );
}

#[test]
fn finds_what_is_too_tight() {
    assert_eq!(tight("fn a() {}\nfn b() {}\n"), [2]);
    assert_eq!(tight("use x;\n/// Text.\n#[test]\npub fn b() {}\n"), [2]);
    assert!(tight("impl A {\n    fn a() {}\n\n    fn b() {}\n}\n").is_empty());
    assert!(tight("struct A;\nstruct B;\n").is_empty());
}
