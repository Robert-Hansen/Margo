pub use margo_core::work::*;

/// Break a text into lines between words. The last line ends in "…" if more follows.
pub fn wrapped(value: &str, limit: usize, lines: usize) -> Vec<String> {
    let limit = limit.max(4);
    let mut rest: Vec<char> = value.trim().chars().collect();
    let mut result = Vec::new();
    while !rest.is_empty() && result.len() < lines {
        let last = result.len() + 1 == lines;
        if rest.len() <= limit {
            result.push(rest.drain(..).collect());
            break;
        }
        // A word longer than half a line is cut.
        let cut = (limit / 2..=limit)
            .rev()
            .find(|i| rest[*i].is_whitespace())
            .unwrap_or(limit);
        let mut part: String = rest.drain(..cut).collect();
        while rest.first().is_some_and(|c| c.is_whitespace()) {
            rest.remove(0);
        }
        if last {
            if part.chars().count() >= limit {
                part.pop();
            }
            part.push('…')
        }
        result.push(part)
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_texts_break_between_words() {
        assert_eq!(
            wrapped("I found the map last week", 12, 3),
            ["I found the", "map last", "week"]
        );
        assert_eq!(wrapped("one two three four", 8, 2), ["one two", "three…"]);
        assert_eq!(wrapped("abcdefghijkl", 5, 2), ["abcde", "fghi…"]);
        assert_eq!(wrapped("  ", 5, 2), [] as [std::string::String; 0]);
    }
}
