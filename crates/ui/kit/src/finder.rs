//! Lets the search of Preferences find what a page draws. The names come from the drawing
//! itself, so there is no list to keep up to date.
pub use margo_core::finder::*;

use super::*;
use std::{cell::RefCell, collections::HashMap};

struct Named {
    name: String,
    words: String,
    heading: bool,
}

thread_local! {
    /// What was named while a page is read. `None` while it is only drawn.
    static NAMED: RefCell<Option<HashMap<String, Named>>> = const { RefCell::new(None) };
}

/// Something that can be found.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub section: String,
    /// Its explanation, its choices and related words, in small letters.
    pub words: String,
    pub place: Place,
}

/// Whether a page is read for the search now, and not drawn.
pub fn reading() -> bool {
    NAMED.with_borrow(|all| all.is_some())
}

fn named(el: El, prefix: &str, name: &str, words: &str) -> El {
    if name.is_empty() {
        return el;
    }
    let el = if el.key.as_deref().is_none() {
        el.key(format!("{prefix}-{name}"))
    } else {
        el
    };
    NAMED.with_borrow_mut(|all| {
        if let (Some(all), Some(key)) = (all, el.key.as_deref()) {
            let now = Named {
                name: name.into(),
                words: words.into(),
                heading: prefix == "section",
            };
            all.insert(key.into(), now);
        }
    });
    el
}

/// Lets the search find a part of a page that is not drawn by `controls::setting`.
/// `words` are others that people may look for.
pub fn findable(el: El, name: &str, words: &str) -> El {
    named(el, "part", name, words)
}

/// A line drawn by `controls::setting`.
pub fn line(el: El, name: &str) -> El {
    named(el, "setting", name, "")
}

/// A title. What follows it belongs to its section.
pub fn heading(el: El, name: &str) -> El {
    named(el, "section", name, "")
}

/// More words that lead to a setting, such as those of rows that only show when it is on.
pub fn also(el: El, words: &str) -> El {
    NAMED.with_borrow_mut(|all| {
        if let (Some(all), Some(key)) = (all, el.key.as_deref())
            && let Some(now) = all.get_mut(key)
        {
            now.words.push(' ');
            now.words.push_str(words)
        }
    });
    el
}

/// Everything that can be found on a page. `root` is the key it is drawn under.
pub fn read(page: usize, root: &str, draw: impl FnOnce() -> El) -> Vec<Entry> {
    NAMED.set(Some(HashMap::new()));
    let pane = draw();
    let named = NAMED.take().unwrap_or_default();
    let mut out = Vec::new();
    collect(&pane, &named, page, root, &mut String::new(), &mut out);
    out
}

fn collect(
    el: &El,
    named: &HashMap<String, Named>,
    page: usize,
    above: &str,
    section: &mut String,
    out: &mut Vec<Entry>,
) {
    let key = el.key.as_deref();
    if let Some(key) = key
        && let Some(it) = named.get(key)
    {
        let mut words = it.words.clone();
        if it.heading {
            section.clear()
        } else {
            texts(el, &it.name, &mut words)
        }
        out.push(Entry {
            name: it.name.clone(),
            section: section.clone(),
            words: words.to_lowercase(),
            place: Place {
                page,
                above: above.into(),
                key: key.into(),
            },
        });
        if it.heading {
            section.clone_from(&it.name)
        }
    }
    for child in &el.children {
        collect(child, named, page, key.unwrap_or(above), section, out)
    }
}

/// The texts inside, without the name and without what somebody typed into a field.
fn texts(el: &El, name: &str, out: &mut String) {
    if el.cold.input.is_some() {
        return;
    }
    if let Some(text) = &el.text
        && &*text.content != name
    {
        out.push(' ');
        out.push_str(&text.content)
    }
    for child in &el.children {
        texts(child, name, out)
    }
}

/// How well a search fits, where zero is best. All its words have to be found, and one has
/// to be about the setting itself, not just about its page.
fn rank(query: &str, name: &str, words: &str, place: &str) -> Option<u8> {
    let begins = |text: &str, part: &str| {
        text.split(|c: char| !c.is_alphanumeric())
            .any(|word| word.starts_with(part))
    };
    let own = |part: &str| name.contains(part) || begins(words, part);
    let mut parts = query.split_whitespace();
    if !parts.clone().all(|p| own(p) || begins(place, p)) || !parts.any(own) {
        return None;
    }
    Some(if name.starts_with(query) {
        0
    } else if begins(name, query) {
        1
    } else if name.contains(query) {
        2
    } else {
        3
    })
}

/// The entries that fit, the best first. `title` names a page.
pub fn matches(all: Vec<Entry>, query: &str, title: impl Fn(usize) -> &'static str) -> Vec<Entry> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u8, Entry)> = all
        .into_iter()
        .filter_map(|e| {
            let place = format!("{} {}", title(e.place.page), e.section).to_lowercase();
            Some((rank(&query, &e.name.to_lowercase(), &e.words, &place)?, e))
        })
        .collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}

/// Marks a setting in its page, so that the eye finds it too. The keyboard goes on from there.
pub fn mark(pane: &mut El, place: &Place) {
    seek(pane, place, false);
}

fn seek(el: &mut El, place: &Place, inside: bool) -> bool {
    if inside && el.key.as_deref() == Some(&place.key) {
        let found = std::mem::replace(el, rune::el());
        // The page cuts off what is outside of it, so the ring stays inside the line.
        *el = found
            .fill(controls::mark().alpha(0.13))
            .radius(8.)
            .focusable(true)
            .focus_ring(2., -2., controls::focus_color(LIGHT.get()));
        // Lines reach from edge to edge, so their text would touch the end of the colour.
        if place.key.starts_with("setting-") {
            let line = std::mem::replace(el, rune::el());
            *el = line.px(12.)
        }
        return true;
    }
    let inside = inside || el.key.as_deref() == Some(&place.above);
    el.children
        .iter_mut()
        .any(|child| seek(child, place, inside))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> El {
        let line = |name, desc| controls::setting(name, desc, el());
        col()
            .key("root")
            .child(controls::section("Window"))
            .child(also(line("Colors", "Dark or light"), "theme"))
            .child(col().key("one").child(line("Status", "")))
            .child(controls::section("Access"))
            .child(col().key("two").child(line("Status", "")))
            .child(line("", ""))
    }

    fn found(query: &str) -> Vec<String> {
        matches(read(1, "root", page), query, |_| "General")
            .into_iter()
            .map(|e| format!("{}/{}", e.place.above, e.place.key))
            .collect()
    }

    #[test]
    fn a_page_tells_what_can_be_found() {
        let all = read(1, "root", page);
        let names: Vec<_> = all.iter().map(|e| (&*e.section, &*e.name)).collect();
        let expected = [
            ("", "Window"),
            ("Window", "Colors"),
            ("Window", "Status"),
            ("", "Access"),
            ("Access", "Status"),
        ];
        assert_eq!(names, expected);
        // Drawing alone keeps nothing.
        page();
        assert!(NAMED.take().is_none());
    }

    #[test]
    fn words_find_settings() {
        for query in ["colors", "OLO", " dark ", "theme", "general colors"] {
            assert_eq!(found(query), ["root/setting-Colors"], "{query}");
        }
        assert_eq!(found("access status"), ["two/setting-Status"]);
        assert_eq!(found("status").len(), 2);
        // A page alone does not bring everything on it, nor does the middle of a word.
        for query in ["", "general", "ark", "colors zebra"] {
            assert!(found(query).is_empty(), "{query}");
        }
    }

    #[test]
    fn only_the_opened_one_is_marked() {
        let mut pane = page();
        let place = Place {
            page: 1,
            above: "two".into(),
            key: "setting-Status".into(),
        };
        mark(&mut pane, &place);
        let fill = |i: usize| pane.children[i].children[0].vis.fill;
        assert_ne!(fill(2), fill(4));
    }

    #[test]
    fn the_page_does_not_cut_off_the_ring() {
        let mut pane = page();
        let place = Place {
            page: 1,
            above: "root".into(),
            key: "setting-Colors".into(),
        };
        mark(&mut pane, &place);
        let ring = pane.children[1].cold.focus.ring.expect("no own ring");
        assert!(ring.width > 0. && ring.offset + ring.width <= 0.);
    }
}
