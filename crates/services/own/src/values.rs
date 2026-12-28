//! The values in an answer: a list to choose from, and one of them as people read it.
use margo_language as language;
use margo_language::t;
use serde_json::Value;

/// More would be no help to anybody who looks for one.
const MOST: usize = 200;
const DEEP: usize = 8;
/// Lists go on in the same way.
const ITEMS: usize = 10;

/// One line of the answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Where it is, as a JSON pointer.
    pub at: String,
    pub name: String,
    pub depth: usize,
    /// None for the name of a group.
    pub value: Option<String>,
}

/// Everything somebody can choose, in the order of the answer.
pub fn rows(answer: &Value) -> Vec<Row> {
    let mut all = Vec::new();
    if !answer.is_object() && !answer.is_array() {
        all.push(Row {
            at: String::new(),
            name: t!("own-answer").into(),
            depth: 0,
            value: Some(text(answer)),
        })
    }
    list(answer, "", 0, &mut all);
    all
}

fn list(value: &Value, at: &str, depth: usize, all: &mut Vec<Row>) {
    let inside: Vec<(String, &Value)> = match value {
        Value::Object(parts) => parts.iter().map(|(k, v)| (k.clone(), v)).collect(),
        Value::Array(items) => {
            let first = items.iter().take(ITEMS).enumerate();
            first.map(|(i, v)| (i.to_string(), v)).collect()
        }
        _ => return,
    };
    for (name, value) in inside {
        if all.len() >= MOST || depth >= DEEP {
            return;
        }
        let at = format!("{at}/{}", name.replace('~', "~0").replace('/', "~1"));
        let group = value.is_object() || value.is_array();
        all.push(Row {
            at: at.clone(),
            name: if name.is_empty() { "…".into() } else { name },
            depth,
            value: (!group).then(|| text(value)),
        });
        list(value, &at, depth + 1, all)
    }
}

/// A value as a number, also when it is in quotes.
pub fn number(value: &Value) -> Option<f64> {
    let typed = || value.as_str()?.trim().parse().ok();
    let number: Option<f64> = value.as_f64().or_else(typed);
    number.filter(|n| n.is_finite())
}

/// With as many decimals as somebody wants to read.
pub fn written(n: f64) -> String {
    let most = if n.abs() < 1. { 4 } else { 2 };
    let exact = |decimals: &usize| {
        let whole = 10_f64.powi(*decimals as i32);
        ((n * whole).round() / whole - n).abs() < 1e-9
    };
    let decimals = (0..most).find(exact).unwrap_or(most);
    language::decimal(n, decimals)
}

/// Digits in quotes that mean more than their number: an id such as 007, or the zero at the end of
/// 3.10.
fn exact(words: &str) -> Option<String> {
    let digits = words.strip_prefix('-').unwrap_or(words);
    let (whole, rest) = digits.split_once('.').unwrap_or((digits, ""));
    let plain = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !plain(whole) || !plain(rest) {
        return None;
    }
    if whole.len() > 1 && whole.starts_with('0') {
        return Some(words.into());
    }
    (rest.len() <= 2).then(|| language::point(words.into()))
}

/// The value as it came, for somebody who wants to see text.
pub fn plain(value: &Value) -> String {
    match value {
        Value::String(words) => short(words),
        _ => text(value),
    }
}

fn short(words: &str) -> String {
    let words: Vec<_> = words.split_whitespace().collect();
    words.join(" ").chars().take(240).collect()
}

pub fn text(value: &Value) -> String {
    if let Some(words) = value.as_str().and_then(|words| exact(words.trim())) {
        return words;
    }
    if let Some(n) = number(value) {
        return written(n);
    }
    match value {
        Value::Bool(true) => t!("own-yes").into(),
        Value::Bool(false) => t!("own-no").into(),
        Value::String(words) => short(words),
        // It was a single value when somebody chose it.
        Value::Array(all) => all.len().to_string(),
        Value::Object(all) => all.len().to_string(),
        Value::Null | Value::Number(_) => "–".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_value_can_be_chosen() {
        let answer = json!({"wind": {"speed": 72, "a/b~c": "3.50"}, "list": [true, null]});
        let all = rows(&answer);
        for row in all.iter().filter(|row| row.value.is_some()) {
            let found = answer.pointer(&row.at).unwrap();
            assert_eq!(row.value.as_deref(), Some(&*text(found)));
        }
        assert_eq!(all.iter().filter(|row| row.value.is_none()).count(), 2);
        // An answer that is only a number.
        assert_eq!(rows(&json!(72))[0].value.as_deref(), Some("72"));
    }

    #[test]
    fn numbers_are_short() {
        for (value, said) in [
            (json!(72), "72"),
            (json!(72.0), "72"),
            (json!(8.76543), "8.77"),
            (json!("3.5"), "3.5"),
            (json!("3.10"), "3.10"),
            (json!("007"), "007"),
            (json!("84210.50000000"), "84210.5"),
            (json!(0.00123), "0.0012"),
            (json!(-4), "-4"),
            (json!("  west \n wind"), "west wind"),
        ] {
            assert_eq!(text(&value), said);
        }
        assert_eq!(number(&json!("NaN")), None);
    }

    #[test]
    fn a_huge_answer_stays_a_short_list() {
        let mut deep = json!(1);
        for _ in 0..60 {
            deep = json!({"in": deep, "all": vec![7; 500]})
        }
        assert!(rows(&deep).len() <= MOST);
    }
}
