//! The line above a page: where to go, the search, and what the page can show.
use super::*;

/// From this width the choices of a page stand beside the search.
pub const WIDE: f32 = 1530.;

/// The width of a key that is as wide as its name.
pub fn fit(name: &str, u: f32) -> f32 {
    let font = studio::font(TOUCH * 0.365 * u, 600.);
    rune_text::measure(name, &[], font, None).0 + 46. * u
}

fn navigation(m: &State, u: f32) -> El {
    let button = |glyph: &str, title: &str, enabled: bool, action: fn(&mut State)| {
        let d = TOUCH * u;
        if enabled {
            icon_button(glyph, title, d, false, action)
                .hover(ink(0.23))
                .press(ink(0.31))
                .key(format!("ytm-nav-{glyph}"))
        } else {
            el().size(d, d)
                .center()
                .child(icons::symbol(glyph, d * 0.52, ink(0.4)))
                .label(title.to_owned())
        }
    };
    row()
        .h(TOUCH * u)
        .center_y()
        .gap(6. * u)
        .child(button("left", t!("common-back"), !m.back.is_empty(), |m| {
            m.navigate(false)
        }))
        .child(button(
            "right",
            t!("common-forward"),
            !m.forward.is_empty(),
            |m| m.navigate(true),
        ))
        .child(button(
            "refresh",
            t!("common-refresh"),
            !m.busy && m.location.is_some(),
            |m| m.load_location(true),
        ))
}

fn tools(m: &State, u: f32) -> El {
    let local = m.local_search();
    let mut tools = row().h(TOUCH * u).gap(6. * u).center_y();
    if !local {
        tools = tools.child(
            icon_button(
                "search",
                t!("common-search"),
                TOUCH * u,
                false,
                State::search,
            )
            .key("ytm-search"),
        )
    }
    tools = tools.child(
        icon_button(
            if m.keys { "close" } else { "keyboard" },
            t!("music-touch-keyboard"),
            TOUCH * u,
            false,
            |m| {
                if m.keys || m.local_search() || local_audio() {
                    m.keys = !m.keys
                } else {
                    m.open_search()
                }
            },
        )
        .key("ytm-keyboard"),
    );
    if local && !m.library_query.text.is_empty() {
        tools = tools.child(
            icon_button(
                "trash",
                t!("common-clear-search"),
                TOUCH * u,
                false,
                State::clear_filter,
            )
            .key("ytm-clear"),
        );
        if !m.busy {
            let found = m.matches().len().to_string();
            tools = tools.child(label(found, 18. * u, ink(0.8)))
        }
    }
    tools
}

/// The places on the left take a button of their own, so that they need no line for it.
fn places(m: &State, low: bool, u: f32) -> El {
    let title = if m.names(low) {
        t!("music-collapse")
    } else {
        t!("music-expand")
    };
    icon_button("sidebar-panel", title, TOUCH * u, false, move |m| {
        m.toggle_sidebar(low)
    })
    .hover(ink(0.24))
    .key("ytm-sidebar")
}

fn tabs(m: &State, u: f32) -> El {
    let mut tabs = row().gap(10. * u).center_y();
    for (tab, name) in [
        (LibraryTab::Playlists, t!("music-playlists")),
        (LibraryTab::Albums, t!("music-albums")),
        (LibraryTab::Artists, t!("music-artists")),
    ] {
        tabs = tabs.child(
            key(name, 156. * u, TOUCH * u, m.library_tab == tab, move |m| {
                if m.library_tab != tab {
                    m.library_tab = tab;
                    m.library();
                }
            })
            .key(format!("ytm-tab-{name}")),
        );
    }
    if m.channels.len() > 1 {
        tabs = tabs.child(
            key(
                t!("music-change-channel"),
                206. * u,
                TOUCH * u,
                false,
                |m| {
                    m.category = Category::Account;
                    m.settings = true
                },
            )
            .key("ytm-change-channel"),
        )
    }
    if let Some(active) = m.channels.iter().find(|c| c.active) {
        tabs = tabs.child(label(&active.name, 21. * u, ink(0.82)))
    }
    tabs
}

fn moods(m: &State, u: f32) -> El {
    let mut chips = row().gap(10. * u);
    for (i, (title, q)) in m.chips.iter().enumerate() {
        let params = q.clone();
        let chip = key(title, fit(title, u), TOUCH * u, m.mood == *q, move |m| {
            m.show_home(&params)
        });
        chips = chips.child(chip.key(format!("ytm-mood-{i}")))
    }
    chips
}

/// What the page can show, under a name that stays while the choices do.
fn choices(m: &State, u: f32) -> Option<(&'static str, El)> {
    let blank = m.query.text.trim().is_empty();
    if m.suggests() {
        return Some(("ytm-words", search::words(m, u)));
    }
    if m.keys {
        return None;
    }
    if m.searching() && !local_audio() {
        return (!blank).then(|| ("ytm-kinds", search::kinds(m, u)));
    }
    if m.in_library() && m.account {
        return Some(("ytm-library-tabs", tabs(m, u)));
    }
    (m.heading == "Home" && !m.chips.is_empty()).then(|| ("ytm-moods", moods(m, u)))
}

/// The line above the page and its height with the space below, which may be two lines.
pub fn bar(s: &Deck, w: f32, low: bool, u: f32) -> (El, f32) {
    let m = &s.ytm;
    let wide = w >= WIDE * u;
    let line = TOUCH * u;
    let gap = 10. * u;
    let local = m.local_search();
    let placeholder = if local {
        match m.library_tab {
            LibraryTab::Playlists => t!("music-search-playlists"),
            LibraryTab::Artists => t!("music-search-artists"),
            LibraryTab::Albums => t!("music-search-albums"),
        }
    } else {
        t!("music-search-songs")
    };
    let input = touch::field(placeholder, m.input(), u, |f| {
        f.on_edit(|s: &mut Deck| s.ytm.input_mut())
            .on_submit(|s: &mut Deck, _| s.ytm.search())
    })
    .key(if local { "ytm-filter" } else { "ytm-query" });
    let centered = m.prefs.appearance.centered;
    // The same width on both sides keeps the search centered.
    let side = 266. * u;
    let field = if wide {
        560. * u
    } else {
        w - 2. * (side + gap)
    };
    let before = if wide && centered {
        (w - field) / 2. - gap
    } else {
        side
    };
    let after = w - before - field - 2. * gap;
    let buttons = row()
        .size(before, line)
        .center_y()
        .gap(6. * u)
        .child(places(m, low, u))
        .child(navigation(m, u));
    let choices = choices(m, u);
    let come = |(name, inside): (&'static str, El), w: f32| {
        flair::arrive(pages::strip(inside, w, line, u).key(name))
    };
    let mut end = row()
        .size(after, line)
        .center_y()
        .gap(gap)
        .child(tools(m, u));
    let mut below = None;
    if let Some(all) = choices {
        if wide {
            let taken = if local && !m.library_query.text.is_empty() {
                190.
            } else if local {
                TOUCH
            } else {
                2. * TOUCH + 6.
            };
            end = end.child(come(all, after - taken * u - 2. * gap))
        } else {
            below = Some(come(all, w))
        }
    }
    let top = row()
        .size(w, line)
        .center_y()
        .gap(gap)
        .child(buttons)
        .child(el().w(field).child(input))
        .child(end);
    let space = 12. * u;
    let lines = if below.is_some() { 2. } else { 1. };
    let bar = col().w(w).gap(space).child(top).children(below);
    (bar, lines * (line + space))
}
