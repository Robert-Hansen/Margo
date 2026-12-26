//! Every language has the same texts, and the code uses all of them.
use super::*;
use dates::Written;
use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// These have every text. Other languages may miss some, which then appear in English.
const COMPLETE: [&str; 2] = [DEFAULT, "da-DK"];

type Variables = BTreeSet<String>;

fn inline(found: &InlineExpression<&str>, out: &mut Variables) {
    match found {
        InlineExpression::VariableReference { id } => {
            out.insert(id.name.into());
        }
        InlineExpression::Placeable { expression } => expressions(expression, out),
        _ => {}
    }
}

fn expressions(found: &Expression<&str>, out: &mut Variables) {
    match found {
        Expression::Inline(found) => inline(found, out),
        Expression::Select { selector, variants } => {
            inline(selector, out);
            for variant in variants {
                variables(&variant.value, out)
            }
        }
    }
}

fn variables(pattern: &Pattern<&str>, out: &mut Variables) {
    for part in &pattern.elements {
        if let PatternElement::Placeable { expression } = part {
            expressions(expression, out)
        }
    }
}

/// The texts of a language with the variables of each, and everything that is wrong with it.
fn messages(files: &[(&str, &str)]) -> (BTreeMap<String, Variables>, Vec<String>) {
    let (mut all, mut wrong) = (BTreeMap::new(), Vec::new());
    for (topic, file) in files {
        let read = fluent_syntax::parser::parse(*file).unwrap_or_else(|(rest, errors)| {
            wrong.push(format!("{topic}.ftl cannot be read: {errors:?}"));
            rest
        });
        for entry in read.body {
            let Entry::Message(message) = entry else {
                continue;
            };
            let id = message.id.name;
            let rest = id.strip_prefix(topic);
            if !rest.is_some_and(|rest| rest.starts_with('-')) {
                wrong.push(format!("{id} does not begin with {topic}, its file"))
            }
            let mut used = Variables::new();
            match &message.value {
                Some(value) => variables(value, &mut used),
                None => wrong.push(format!("{id} is empty")),
            }
            if all.insert(id.to_owned(), used).is_some() {
                wrong.push(format!("{id} is there twice"))
            }
        }
    }
    (all, wrong)
}

fn files(tag: &str) -> &'static [(&'static str, &'static str)] {
    LOCALES[position(tag).unwrap()].1
}

fn in_english() -> BTreeMap<String, Variables> {
    messages(files(DEFAULT)).0
}

fn report(what: &str, wrong: &[String]) {
    assert!(wrong.is_empty(), "{what}:\n{}", wrong.join("\n"))
}

#[test]
fn the_texts_of_every_language_fit() {
    let english = in_english();
    let topics = |tag| files(tag).iter().map(|f| f.0).collect::<Vec<_>>();
    for (tag, files) in LOCALES {
        let complete = COMPLETE.contains(tag);
        if complete {
            assert_eq!(topics(tag), topics(DEFAULT), "The files of {tag}")
        }
        let (texts, mut wrong) = messages(files);
        for (id, used) in &english {
            match texts.get(id) {
                None if complete || id == "language-name" => wrong.push(format!("{id} is missing")),
                Some(own) if own != used => {
                    wrong.push(format!("{id} uses {own:?}, English {used:?}"))
                }
                _ => {}
            }
        }
        let more = texts.keys().filter(|id| !english.contains_key(*id));
        wrong.extend(more.map(|id| format!("{id} is not in {DEFAULT}")));
        report(&format!("locales/{tag}"), &wrong)
    }
}

/// The names after `t!(` and `id!(` in a file, with the names of the variables they get.
fn uses(code: &str) -> Vec<(String, Variables)> {
    let mut found = Vec::new();
    for (at, _) in code.match_indices("!(") {
        let before = &code[..at];
        let name = before.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_');
        let name = &before[name.len()..];
        let rest = code[at + 2..].trim_start();
        let Some((id, rest)) = rest.strip_prefix('"').and_then(|r| r.split_once('"')) else {
            continue;
        };
        if matches!(name, "t" | "id") {
            found.push((id.into(), given(rest)))
        }
    }
    found
}

/// The names before `=` in the rest of a call.
fn given(rest: &str) -> Variables {
    let (mut depth, mut quoted, mut begins, mut last) = (0, false, false, ' ');
    let mut names = Variables::new();
    for (at, c) in rest.char_indices() {
        if c == '"' && last != '\\' {
            quoted = !quoted
        }
        last = c;
        if quoted {
            continue;
        }
        match c {
            ')' if depth == 0 => break,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => begins = true,
            // The count of `id!`.
            _ if begins && c.is_numeric() => {
                begins = false;
                names.insert("count".into());
            }
            _ if begins && c.is_alphabetic() => {
                begins = false;
                if let Some((name, _)) = rest[at..].split_once('=') {
                    names.insert(name.trim().into());
                }
            }
            _ => {}
        }
    }
    names
}

fn look(folder: &Path, seen: &mut impl FnMut(&Path, &str)) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            look(&path, seen)
        } else if path.extension().is_some_and(|e| e == "rs") {
            seen(&path, &fs::read_to_string(&path).unwrap())
        }
    }
}

#[test]
fn the_code_and_the_texts_belong_together() {
    let english = in_english();
    // This crate uses it without a macro.
    let mut used = BTreeSet::from(["language-name".to_owned()]);
    let mut wrong = Vec::new();
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    look(crates, &mut |path, code| {
        if path.starts_with(env!("CARGO_MANIFEST_DIR")) && !path.ends_with("dates.rs") {
            return;
        }
        for (id, names) in uses(code) {
            let place = path.display();
            match english.get(&id) {
                None => wrong.push(format!("{place}: {id} is not in locales")),
                Some(own) if *own != names => {
                    wrong.push(format!("{place}: {id} gets {names:?}, but has {own:?}"))
                }
                _ => {}
            }
            used.insert(id);
        }
    });
    used.insert("language-decimal-point".into());
    // scripts/dmg.sh puts these into the Mac app.
    used.extend(["mac-apple-events", "mac-local-network"].map(String::from));
    let unused = english.keys().filter(|id| !used.contains(*id));
    wrong.extend(unused.map(|id| format!("{id} is not used")));
    report("Texts", &wrong)
}

#[test]
fn finds_the_texts_in_code() {
    let code = "at!(\"x\"); t!(\n  \"a-b\",\n  count = f(1, \"=\"),\n  name = b,\n) id!(\"c-d\") id!(\"e-f\", 5)";
    let names = ["count", "name"].map(String::from).into();
    let expected = [
        ("a-b".to_owned(), names),
        ("c-d".to_owned(), Variables::new()),
        ("e-f".to_owned(), ["count".into()].into()),
    ];
    assert_eq!(uses(code), expected);
}

#[test]
fn every_language_writes_dates() {
    use chrono::{
        NaiveDate,
        format::{Item, StrftimeItems},
    };

    let date = NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
    for (tag, _) in LOCALES {
        choose(tag);
        for id in in_english().keys().filter(|id| id.starts_with("dates-")) {
            let good = StrftimeItems::new(text(id)).all(|item| !matches!(item, Item::Error));
            assert!(good, "{tag}: {id} = {}", text(id))
        }
        assert_eq!(t!("dates-letters").split(' ').count(), 7, "{tag}");
    }
    choose("da-DK");
    assert_eq!(date.written(t!("dates-long")), "onsdag den 23. december");
    choose(DEFAULT);
    assert_eq!(date.written(t!("dates-long")), "Wednesday 23 December");
}

#[test]
fn counts_and_numbers_follow_the_language() {
    let days = || [1, 3].map(|n| t!("dates-days", count = n));
    choose("da-DK");
    assert_eq!(days(), ["1 dag", "3 dage"]);
    assert_eq!(named(id!("dates-days", 7)), "7 dage");
    assert_eq!(named(id!("dates-today")), "I dag");
    assert_eq!(decimal(2.5, 2), "2,50");
    choose(DEFAULT);
    assert_eq!(days(), ["1 day", "3 days"]);
    assert_eq!(decimal(2.5_f32, 1), "2.5");
}

#[test]
fn english_fills_in() {
    let broken = [("a", "a-one = En\na-two = { $\na-three = { $count } to\n")];
    let danish = read("da-DK", &broken);
    let english = read(
        DEFAULT,
        &[("a", "a-one = One\na-two = Two\na-four = { $count } four\n")],
    );
    let both = || [&danish, &english].into_iter();
    // A mistake in a file loses one text, not all.
    assert_eq!(plain(both(), "a-one"), "En");
    assert_eq!(plain(both(), "a-two"), "Two");
    let count = |id| fill(both(), id, [("count", Value::from(&4))]);
    assert_eq!(count("a-three"), "4 to");
    assert_eq!(count("a-four"), "4 four");
    // What is nowhere shows its own name, such as names that need no translation.
    assert_eq!(plain(both(), "CPU / RAM"), "CPU / RAM");
    assert_eq!(count("a-five"), "a-five");
    // So does a language that is not there.
    choose("da-DK");
    choose("xx-XX");
    assert_eq!(current(), DEFAULT);
}

#[test]
fn languages_are_listed_by_their_own_names() {
    let all = all();
    assert_eq!(all[0], (DEFAULT, "English"));
    assert!(all.contains(&("da-DK", "Dansk")));
}

#[test]
fn finds_the_english_of_a_shown_text() {
    choose("da-DK");
    assert_eq!(
        source(t!("common-save-failed")).as_deref(),
        Some(english("common-save-failed"))
    );
    let shown = t!("installer-not-written", name = "Min sang.mp3");
    let found = source(&shown).unwrap();
    assert!(
        found.contains("<name>") && !found.contains("sang"),
        "{found}"
    );
    assert_eq!(source("Something nobody wrote"), None);
    // What fills a text may have words of the text itself.
    let tricky = t!("installer-not-written", name = shown);
    assert_eq!(source(&tricky).unwrap(), found);
}

/// Texts of two languages made for `source`: the chosen one, then English.
fn source_of(shown: &str) -> Option<String> {
    let english = read(
        DEFAULT,
        &[(
            "a",
            "a-ask = Remove { $name }?
a-open = Open { $name } now
a-drop = Remove { $name }
a-pair = Pair { $a }{ $b }.
a-short = { $a } on
a-less = { $a } from { $b }
a-more = { $a } from the list { $b }
a-days =
    { $count ->
        [one] { $count } day until { $name }
       *[other] { $count } days until { $name }
    }
",
        )],
    );
    let danish = read(
        "da-DK",
        &[(
            "a",
            "a-open = Åbn { $name } nu
a-days =
    { $count ->
        [one] { $count } dag til { $name }
       *[other] { $count } dage til { $name }
    }
",
        )],
    );
    crate::source::find(&[&danish, &english], &english, shown)
}

#[test]
fn source_keeps_only_the_fixed_words() {
    let found = |shown| source_of(shown);
    let is = |shown, english: &str| assert_eq!(found(shown).as_deref(), Some(english), "{shown}");
    is("Åbn Min sang nu", "Open <name> now");
    is("Åbn  nu", "Open <name> now");
    is("1 dag til Anna", "<name> day until <name>");
    is("3 dage til Anna", "<name> days until <name>");
    // What the chosen language misses was shown in English.
    is("Pair onetwo.", "Pair <name><name>.");
    // The one with the most fixed letters.
    is("x from the list y", "<name> from the list <name>");
    is("x from y", "<name> from <name>");
    // Of those with as many letters, the one with more of the rest.
    is("Remove x?", "Remove <name>?");
    // Too few letters to tell it from anything else.
    assert_eq!(found("Anna on"), None);
    // The fixed words must be at both ends.
    assert_eq!(found("Åbn Anna nu!"), None);
    assert_eq!(found("Så: Åbn Anna nu"), None);
    assert_eq!(found("Åbn nu"), None);
}
