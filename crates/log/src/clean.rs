//! Takes private things out of a text: people send this log to strangers.
use regex::Regex;
use std::{borrow::Cow, env, sync::LazyLock};

/// Each rule and what stands in place of what it finds. The order matters: a link has a path in
/// it, and may have an account.
static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    // How a path begins. File names have spaces, so it ends only with its line or a `"`.
    let drive = r"\b[A-Za-z]:[\\/]|\\\\|~[\\/]";
    // A slash that begins a folder, or a file right below the root.
    let root = r#"/[^/\s"][^/"\n]*(?:/|\.\d?[A-Za-z][A-Za-z0-9]{0,7}\b)"#;
    // What a link ends with, so that a full stop or a quote after it stays.
    let end = r#"[^\s"'<>.,;:()\[\]{}]"#;
    [
        // A file written as a link is a path, with spaces and all.
        (r#"(?i)\bfile:/+[^"\n]*"#.to_owned(), "<file>"),
        (
            format!(r#"(?i)\b(?:[a-z][a-z0-9+.-]*://|www\.)[^\s"<>]*{end}"#),
            "<link>",
        ),
        // A name may have an apostrophe, so a path in quotes ends at the last one on its line.
        (format!(r#"'(?:{drive}|{root})[^"\n]*'"#), "'<file>'"),
        (format!(r#"(?:{drive})[^"\n]*"#), "<file>"),
        (
            // Not after a letter or a number, as in `km/h` or `board/src/layout.rs`.
            format!(r#"(?m)(^|[^\p{{L}}\p{{N}}/]){root}[^"\n]*"#),
            "${1}<file>",
        ),
        (
            r"(?:[\w.+%-]+')*[\w.+%-]+@[\w-]+(?:\.[\w-]+)+".to_owned(),
            "<account>",
        ),
        // A link without `https://`: a host with something after it.
        (
            format!(
                r#"(?i)\b(?:(?:[\w-]+\.)+\p{{L}}{{2,}}|localhost|(?:\d{{1,3}}\.){{3}}\d{{1,3}})(?::\d+)?/[^\s"<>]*{end}"#
            ),
            "<link>",
        ),
        (
            r#"(?i)\b((?:set-)?cookie["']?\s*[:=]\s*)[^\n]+"#.to_owned(),
            "${1}<hidden>",
        ),
        (
            concat!(
                r"(?i)\b((?:[\w-]*(?:token|secret|password|passwd|api[_-]?key|authorization)",
                r#"|pwd|key|auth|sig|sid)["']?\s*[:=]\s*["']?)"#,
                r#"(?:(?:bearer|basic)\s+)?[^\s"'&,;<>]+"#,
            )
            .to_owned(),
            "${1}<hidden>",
        ),
        (
            r"(?i)\b(bearer\s+)[a-z0-9._~+/=-]{8,}".to_owned(),
            "${1}<hidden>",
        ),
        (r"\b(?:\d{1,3}\.){3}\d{1,3}\b".to_owned(), "<address>"),
        // All eight groups or so, or a short one with `::`. That begins with a number or four
        // letters and ends a word, so that `f32::add` and `f64::MAX` stay.
        (
            concat!(
                r"(?i)\b(?:[0-9a-f]{1,4}:){4,7}[0-9a-f]{1,4}\b",
                r"|\b(?:\d[0-9a-f]{0,3}|[a-f][0-9a-f]{3})(?::[0-9a-f]{1,4})*::",
                r"(?:[0-9a-f]{1,4}(?::[0-9a-f]{1,4})*)?\b{end-half}",
            )
            .to_owned(),
            "<address>",
        ),
    ]
    .into_iter()
    .map(|(rule, put)| (Regex::new(&rule).expect("a rule that compiles"), put))
    .collect()
});

/// The names of the person and the computer, as the system tells them.
static NAMES: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let told: Vec<_> = ["USERNAME", "USER", "COMPUTERNAME", "HOSTNAME"]
        .iter()
        .filter_map(|v| env::var(v).ok())
        .collect();
    names(&told)
});

/// Finds these names as whole words. Very short ones would hit too much.
pub(crate) fn names(names: &[String]) -> Option<Regex> {
    let mut names: Vec<_> = names.iter().filter(|n| n.chars().count() >= 3).collect();
    if names.is_empty() {
        return None;
    }
    // The longest first, as one name may begin with another.
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    let either: Vec<_> = names.iter().map(|n| regex::escape(n)).collect();
    let rule = format!(
        r"(?i)\b{{start-half}}(?:{})\b{{end-half}}",
        either.join("|")
    );
    Regex::new(&rule).ok()
}

pub fn clean(text: &str) -> String {
    let mut text = Cow::Borrowed(text);
    let names = NAMES.iter().map(|n| (n, "<name>"));
    for (rule, put) in RULES.iter().map(|(r, p)| (r, *p)).chain(names) {
        if let Cow::Owned(changed) = rule.replace_all(&text, put) {
            text = Cow::Owned(changed);
        }
    }
    text.into_owned()
}
