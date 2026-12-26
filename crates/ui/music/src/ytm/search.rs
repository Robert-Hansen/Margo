//! Help with finding music: words while typing, earlier searches, and what to look for.
pub use margo_ui_kit::ytm::search::*;

use super::*;

/// Words to tap in one row: suggestions while typing, earlier searches before that.
pub fn words(m: &State, u: f32) -> El {
    let empty = m.query.text.trim().is_empty();
    let list = if empty { m.recent() } else { &m.finder.words };
    let mut line = row().h(TOUCH * u).gap(10. * u).center_y();
    if list.is_empty() {
        return line.children(empty.then(|| hint(u)));
    }
    if empty {
        line = line.child(clear(u))
    }
    for (i, text) in list.iter().enumerate() {
        let words = text.clone();
        line = line.child(
            key(text, fit(text, u), TOUCH * u, false, move |m| {
                m.look_for(&words)
            })
            .key(format!("ytm-word-{i}")),
        )
    }
    line
}

pub fn hint(u: f32) -> El {
    label(t!("music-type-something"), 21. * u, ink(0.72))
}

fn clear(u: f32) -> El {
    let name = t!("music-clear-recent");
    key(name, fit(name, u), TOUCH * u, false, State::forget_searches).key("ytm-forget")
}

/// Earlier searches as a list, beside the keyboard while nothing is typed.
pub fn earlier(m: &State, w: f32, h: f32, u: f32) -> El {
    let list = m.recent();
    if list.is_empty() {
        return col().size(w, h).center().child(hint(u));
    }
    let gap = 10. * u;
    let half = (w - 20. * u - gap) / 2.;
    let mut rows = col()
        .size(w, h)
        .gap(gap)
        .scroll(rune::ScrollSpec::default());
    for (n, pair) in list.chunks(2).enumerate() {
        let mut line = row().gap(gap);
        for (i, text) in pair.iter().enumerate() {
            let words = text.clone();
            let face = row()
                .size(half, 68. * u)
                .center_y()
                .gap(16. * u)
                .radius(14. * u)
                .fill(ink(0.21))
                .hover(ink(0.27))
                .press(ink(0.33))
                .child(el().w(2. * u))
                .child(icons::symbol("search", 24. * u, ink(0.7)))
                .child(music::scrolling_label(
                    text,
                    22. * u,
                    half - 90. * u,
                    ink(1.),
                ))
                .role("button")
                .label(text.clone())
                .clickable()
                .focusable(true)
                .on_press(move |s: &mut Deck| s.ytm.look_for(&words));
            line = line.child(face.key(format!("ytm-word-{}", 2 * n + i)))
        }
        rows = rows.child(line)
    }
    rows.child(clear(u)).key("ytm-earlier")
}

/// Buttons for the kinds of results.
pub fn kinds(m: &State, u: f32) -> El {
    let mut line = row().h(TOUCH * u).gap(10. * u).center_y();
    for name in KINDS {
        let title = ytm::heading(name);
        let wide = fit(title, u).max(110. * u);
        line = line.child(
            key(title, wide, TOUCH * u, m.search_kind() == name, move |m| {
                if m.search_kind() != name {
                    let q = m.location.as_ref().map_or_default(|p| p.q.clone());
                    let keys = m.keys;
                    m.browse("search", &q, name);
                    m.keys = keys
                }
            })
            .key(format!("ytm-kind-{name}")),
        )
    }
    line
}

pub fn suggest_scene(s: &mut Deck) {
    s.ytm.open = true;
    s.ytm.keys = true;
    s.ytm.query = rune::TextEdit::new("daft pu");
    s.ytm.suggested(&json!({"suggest":"daft pu","words":["daft punk","daft punk get lucky","daft punk one more time","daft punk veridis quo"]}));
}

/// Everything that belongs to some words, while they are typed.
pub fn results_scene(s: &mut Deck) {
    let m = &mut s.ytm;
    m.open = true;
    m.open_search();
    m.query = rune::TextEdit::new("piano");
    m.follow_search("piano");
    // Without the engine a picture forgets the page and says that music is missing.
    m.notice.clear();
    m.visit("search", "piano", "All");
    let song = |i: usize, title: &str| json!({"title":title,"artist":"Solo piano","id":format!("s{i}"),"len":190 + i * 17});
    let list = |title: &str, by: &str, artist: bool| json!({"title":title,"artist":by,"id":title,"list":true,"album":!artist,"artist_page":artist});
    let rows = json!([
        song(0, "Clair de lune"),
        song(1, "Gymnopédie No. 1"),
        song(2, "Arabesque No. 1"),
        list("Evening piano", "Album • Solo piano", false),
        list("Solo piano", "Artist", true),
        song(3, "Rêverie"),
        list("Nocturnes", "Album • Solo piano", false),
    ]);
    m.receive(json!({"request":m.request,"rows":rows}));
    m.receive(
        json!({"suggest":"piano","words":["piano music","piano concerto","piano for sleep"]}),
    );
}

pub fn found_scene(s: &mut Deck) {
    let m = &mut s.ytm;
    m.open = true;
    m.query = rune::TextEdit::new("daft punk");
    m.browse("search", "daft punk", "Albums");
    // Without the engine a picture forgets the page and says that music is missing.
    m.notice.clear();
    m.visit("search", "daft punk", "Albums");
    let rows: Vec<_> = ["Discovery", "Homework", "Human After All", "Alive 2007"]
        .iter()
        .map(|t| json!({"title":t,"artist":"Album • Daft Punk","id":t,"list":true,"album":true}))
        .collect();
    m.receive(json!({"request":m.request,"rows":rows}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_suggestions_are_dropped() {
        let mut s = init();
        suggest_scene(&mut s);
        let m = &mut s.ytm;
        m.query = rune::TextEdit::new("abba");
        m.suggested(&json!({"suggest":"abb","words":["abbey road"]}));
        assert!(!m.finder.words.contains(&"abbey road".into()));
        m.follow_typing();
        assert_eq!(m.finder.asked, "");
        let old = Instant::now().checked_sub(PAUSE * 2).unwrap();
        m.finder.typed = Some((old, "abba".into()));
        m.follow_typing();
        assert_eq!(m.finder.asked, "abba");
    }
}
