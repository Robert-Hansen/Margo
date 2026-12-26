//! Lists of songs, albums and results.
use super::*;

pub fn grid(s: &Deck, w: f32, h: f32, u: f32, visible: &[usize]) -> El {
    let m = &s.ytm;
    if visible.is_empty()
        && m.prefs.content.clean
        && !m.rows.is_empty()
        && m.rows.iter().all(|t| m.hidden(t))
    {
        return col()
            .size(w, h)
            .center()
            .gap(16. * u)
            .child(icons::symbol("queue", 44. * u, ink(0.8)))
            .child(label(t!("music-explicit-hidden"), 26. * u, ink(1.)))
            .child(key(
                t!("music-page-content"),
                270. * u,
                TOUCH * u,
                true,
                |m| {
                    m.settings = true;
                    m.category = Category::Content
                },
            ));
    }
    if visible.is_empty() {
        return col()
            .size(w, h)
            .center()
            .gap(15. * u)
            .child(icons::symbol("search", 47. * u, blue()))
            .child(label(t!("common-no-matches"), 29. * u, ink(1.)))
            .child(label(t!("music-other-name"), 20. * u, ink(0.76)))
            .child(
                key(
                    t!("common-clear-search"),
                    200. * u,
                    TOUCH * u,
                    true,
                    State::clear_filter,
                )
                .key("ytm-reset-search"),
            );
    }
    let heads = !m.in_library();
    let count = (w / (230. * u)).floor().clamp(2., 10.) as usize;
    let gap = 22. * u;
    let room = h - if heads { 132. * u } else { 76. * u };
    let d = ((w - 20. * u + gap) / count as f32 - gap).min(room);
    // On a low screen more of the smaller covers fit in one row.
    let count = (((w - 20. * u + gap) / (d + gap)).floor() as usize).max(count);
    let mut list = col()
        .size(w, h)
        .gap(16. * u)
        .scroll(rune::ScrollSpec::default())
        .key(format!(
            "ytm-grid-{}",
            if m.local_search() {
                m.library_query.text.as_str()
            } else {
                ""
            }
        ));
    let same = |a: &usize, b: &usize| m.rows[*a].section == m.rows[*b].section;
    for group in visible.chunk_by(same) {
        let section = &m.rows[group[0]].section;
        if heads {
            list = list.child(music::scrolling_label(
                if m.heading == "Queue" && !m.source.is_empty() {
                    ytm::heading(&m.source)
                } else if section.is_empty() || (m.heading != "Home" && !m.collection) {
                    ytm::heading(&m.heading)
                } else {
                    section
                },
                31. * u,
                w - 20. * u,
                ink(1.),
            ))
        }
        for part in group.chunks(count) {
            let mut r = row();
            for &idx in part {
                let card = pages::card(s, idx, d, u);
                let queued = m.heading == "Queue" && idx != m.index;
                r = r.child(if queued {
                    let size = [d, d + 72. * u];
                    song_row(idx, &m.rows[idx], card, size, u, flair::Fold::Left, gap)
                } else {
                    el().child(card).pr(gap)
                })
            }
            list = list.child(r)
        }
    }
    list.children(pages::load_more(m, u))
}

pub fn empty_browser(m: &State, w: f32, h: f32, u: f32) -> El {
    let library = m.in_library();
    let search: fn(&mut State) = |m| {
        m.notice.clear();
        m.query = Default::default();
        m.open_search()
    };
    let (glyph, title, detail, action, run): (&str, &str, &str, &str, fn(&mut State)) =
        if !local_audio()
            && m.engine.is_some()
            && !m.account
            && m.heading == "Home"
            && m.notice.is_empty()
        {
            (
                "search",
                t!("music-search-youtube"),
                t!("music-search-youtube-help"),
                t!("common-search"),
                search,
            )
        } else if local_audio() && m.engine.is_some() && m.heading == "Home" {
            (
                "files",
                t!("music-no-local"),
                t!("music-no-local-help"),
                t!("common-refresh"),
                |m| m.show_home(""),
            )
        } else if library && !m.account && m.login {
            (
                "library",
                t!("music-signing-in"),
                t!("music-signing-in-help"),
                "",
                State::sign_in,
            )
        } else if !m.notice.is_empty() && m.engine.is_none() && m.initialized {
            (
                "replay",
                t!("music-unavailable"),
                &m.notice,
                t!("music-reconnect"),
                State::launch,
            )
        } else if library && !m.account {
            (
                "library",
                t!("music-your-library"),
                if m.notice.is_empty() {
                    t!("music-your-library-help")
                } else {
                    &m.notice
                },
                t!("common-sign-in"),
                State::sign_in,
            )
        } else if library && m.library_tab != LibraryTab::Playlists && !m.notice.is_empty() {
            (
                "replay",
                t!("music-no-library"),
                &m.notice,
                t!("common-try-again"),
                State::reload_tab,
            )
        } else if library && m.library_tab == LibraryTab::Playlists && m.library_failed {
            (
                "library",
                t!("music-no-playlists"),
                t!("music-no-playlists-help"),
                t!("common-try-again"),
                State::refresh_library,
            )
        } else if !m.notice.is_empty() {
            let retry: fn(&mut State) = if m.liked_view {
                State::open_likes
            } else {
                match m.heading.as_str() {
                    _ if m.searching() => |m| m.load_location(true),
                    "Charts" => |m| m.browse("charts", "", "Charts"),
                    _ => |m| m.show_home(""),
                }
            };
            (
                "replay",
                t!("music-unavailable"),
                &m.notice,
                if m.liked_view || m.searching() || matches!(m.heading.as_str(), "Charts" | "Home")
                {
                    t!("common-try-again")
                } else {
                    t!("music-go-home")
                },
                retry,
            )
        } else if m.liked_view {
            (
                "heart",
                t!("music-likes-empty"),
                t!("music-likes-empty-help"),
                t!("music-find-song"),
                search,
            )
        } else if library && m.library_tab == LibraryTab::Albums {
            (
                "library",
                t!("music-albums-empty"),
                t!("music-albums-empty-help"),
                t!("music-refresh-albums"),
                State::reload_tab,
            )
        } else if library && m.library_tab == LibraryTab::Artists {
            (
                "library",
                t!("music-artists-empty"),
                t!("music-artists-empty-help"),
                t!("music-refresh-artists"),
                State::reload_tab,
            )
        } else if library {
            (
                "library",
                t!("music-playlists-empty"),
                t!("music-playlists-empty-help"),
                t!("music-refresh-playlists"),
                State::refresh_library,
            )
        } else if m.heading == "Queue" {
            (
                "queue",
                t!("music-queue-empty"),
                t!("music-queue-empty-help"),
                t!("music-find-song"),
                search,
            )
        } else if m.collection {
            (
                "library",
                t!("music-tracks-empty"),
                t!("music-tracks-empty-help"),
                t!("music-find-song"),
                search,
            )
        } else if m.searching() && !m.query.text.trim().is_empty() {
            (
                "search",
                t!("music-nothing-found"),
                t!("music-nothing-found-help"),
                t!("music-search-again"),
                search,
            )
        } else {
            (
                "search",
                t!("music-find-next"),
                t!("music-find-next-help"),
                t!("music-search-music"),
                search,
            )
        };
    let mut body = col()
        .size(w, h)
        .center()
        .gap(13. * u)
        .child(
            el().size(92. * u, 92. * u)
                .radius(46. * u)
                .fill(blue().alpha(0.16))
                .center()
                .child(icons::symbol(glyph, 44. * u, blue())),
        )
        .child(el().h(3. * u))
        .child(label(title, 32. * u, ink(1.)))
        .child(label(detail, 21. * u, ink(0.76)));
    if !action.is_empty() {
        body = body.child(el().h(9. * u)).child(
            key(action, 250. * u, TOUCH * u, true, run)
                .hover(blue().alpha(0.88))
                .press(blue().alpha(0.7))
                .key("ytm-empty-action"),
        );
    }
    body
}

/// What the page holds, in the place that the bar leaves.
fn content(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let inside = if m.rows.is_empty() && (m.busy || m.typing()) {
        pages::bones(m, w, h, u)
    } else if m.rows.is_empty() {
        empty_browser(m, w, h, u).key("ytm-empty")
    } else {
        let mut left = h;
        let mut all = col().size(w, h).gap(12. * u);
        if !m.notice.is_empty() {
            all = all.child(music::scrolling_label(&m.notice, 24. * u, w, ink(0.86)));
            left -= 50. * u
        }
        let page = pages::page(s, w, left, u, &m.matches());
        all.child(flair::arrive(el().child(page).key("ytm-rows")))
    };
    // Results follow the typing, so they stay one page. Every other page comes from its side.
    let key = if m.searching() {
        "ytm-page-search".into()
    } else if m.liked_view {
        "ytm-page-liked".into()
    } else {
        format!("ytm-page-{}", m.request)
    };
    let page = el().size(w, h).child(inside).key(key);
    flair::come(page, [m.way * 80. * u, 0.], 0.)
}

/// The search on a wide screen. The words to tap stand between the field and the keys, where
/// the fingers are, and what they find stands beside them.
fn desk(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let keys = keys_width(w, u);
    let (line, gap) = (TOUCH * u, 10. * u);
    let blank = m.query.text.trim().is_empty();
    let clear = (!m.query.text.is_empty()).then(|| {
        icon_button("trash", t!("common-clear-search"), line, false, |m| {
            m.query = Default::default()
        })
        .key("ytm-clear")
    });
    let close = icon_button("close", t!("music-touch-keyboard"), line, false, |m| {
        m.keys = false
    })
    .key("ytm-keyboard");
    let field = touch::field(t!("music-search-songs"), &m.query, u, |f| {
        f.on_edit(|s: &mut Deck| &mut s.ytm.query)
            .on_submit(|s: &mut Deck, _| s.ytm.search())
    })
    .key("ytm-query");
    let room = keys - (line + gap) * if clear.is_some() { 2. } else { 1. };
    let top = row()
        .size(keys, line)
        .center_y()
        .gap(gap)
        .child(el().w(room).child(field))
        .children(clear)
        .child(close);
    let words = if blank && !m.recent().is_empty() {
        // The earlier searches stand beside the keys.
        search::hint(u)
    } else {
        pages::strip(search::words(m, u), keys, line, u).key("ytm-words")
    };
    let left = col()
        .size(keys, h)
        .gap(gap)
        .child(top)
        .child(row().size(keys, line).center_y().child(words))
        .child(low_keyboard(m, keys, h - 2. * (line + gap), u))
        .key("ytm-keys");
    let side = w - keys - 28. * u;
    let right = if blank {
        search::earlier(m, side, h, u)
    } else {
        col()
            .size(side, h)
            .gap(gap)
            .child(pages::strip(search::kinds(m, u), side, line, u).key("ytm-kinds"))
            .child(content(s, side, h - line - gap, u))
    };
    row()
        .size(w, h)
        .gap(28. * u)
        .child(flair::come(left, [0., 70. * u], 0.))
        .child(right)
}

fn keys_width(w: f32, u: f32) -> f32 {
    (w * 0.45).min(1040. * u)
}

/// The keys, and beside them what they find where there is room.
fn typing(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let wide = w >= bar::WIDE * u;
    let (keys, keyboard) = if wide {
        let keys = keys_width(w, u);
        (keys, low_keyboard(m, keys, h, u))
    } else {
        let keys = w.min(1040. * u);
        (keys, keyboard(m, keys, u))
    };
    let keyboard = flair::come(keyboard.key("ytm-keys"), [0., 70. * u], 0.);
    let body = row().size(w, h).center().gap(28. * u).child(keyboard);
    if !wide {
        return body;
    }
    body.child(content(s, w - keys - 28. * u, h, u))
}

pub fn browser(s: &Deck, w: f32, h: f32, u: f32) -> El {
    let m = &s.ytm;
    let low = w > 1720. * u;
    let left = if m.settings {
        288. * u
    } else {
        (66. + 222. * m.sidebar_fraction(low)) * u
    };
    let mid = w - left - 70. * u;
    let nav = if m.settings {
        settings_nav(s, left, h, u)
    } else {
        sidebar(s, left, h, u)
    };
    let page = if m.settings {
        settings(s, mid, h, u)
    } else if m.keys && mid >= bar::WIDE * u && !m.local_search() && !local_audio() {
        desk(s, mid, h, u)
    } else {
        let (bar, taken) = bar::bar(s, mid, low, u);
        let free = h - taken;
        let below = if m.keys {
            typing(s, mid, free, u)
        } else {
            content(s, mid, free, u)
        };
        // The bar already has the space below it.
        col()
            .size(mid, h)
            .child(el().size(mid, taken).child(bar))
            .child(below)
    };
    row()
        .size(w, h)
        .center_y()
        .gap(22. * u)
        .child(nav)
        .child(el().w(1.).h(h).fill(ink(0.3)))
        .child(page)
}
