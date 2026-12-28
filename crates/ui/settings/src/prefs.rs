//! Preferences: one panel on top of the main window. `Deck::panel` says which page is open;
//! a number from 2 up to `SETUP` is a screen, so then it is closed.
pub use margo_ui_profiles::prefs::library;
pub use margo_ui_profiles::prefs::*;

use super::*;

const NAV: f32 = 216.;
const PAD: f32 = 32.;
/// Room at the sides of a page for the ring around a control.
const RING: f32 = 6.;
/// Page, name, symbol, and related words for the search.
type Page = (usize, &'static str, &'static str, &'static str);
/// The pages in the list, each group under its title.
const GROUPS: [(&str, &[Page]); 4] = [
    (
        id!("prefs-group-look"),
        &[
            (
                THEMES,
                id!("common-themes"),
                "brush",
                id!("prefs-themes-words"),
            ),
            (
                1,
                id!("prefs-style"),
                "theme",
                id!("prefs-appearance-words"),
            ),
            (
                GALLERY,
                id!("prefs-others"),
                "compass",
                id!("prefs-others-words"),
            ),
            (
                SAVERS,
                id!("savers-screensaver"),
                "moon",
                id!("savers-words"),
            ),
        ],
    ),
    (
        id!("prefs-group-alone"),
        &[
            (
                PROFILES,
                id!("prefs-automation"),
                "repeat",
                id!("prefs-automation-words"),
            ),
            (
                CONNECTIONS,
                id!("prefs-connections"),
                "link",
                id!("prefs-connections-words"),
            ),
        ],
    ),
    (
        id!("prefs-group-margo"),
        &[
            (
                PREFS,
                id!("prefs-general"),
                "setup",
                id!("prefs-general-words"),
            ),
            (
                0,
                id!("prefs-displays"),
                "monitor",
                id!("prefs-displays-words"),
            ),
            (
                SHORTCUTS,
                id!("common-shortcuts"),
                "keyboard",
                id!("prefs-shortcuts-words"),
            ),
            (
                BACKUP,
                id!("prefs-backup"),
                "files",
                id!("prefs-backup-words"),
            ),
        ],
    ),
    (
        id!("prefs-group-help"),
        &[
            (
                UPDATES,
                id!("prefs-updates"),
                "updates",
                id!("prefs-updates-words"),
            ),
            (LOG, id!("prefs-log"), "notes", id!("prefs-log-words")),
            (ABOUT, id!("prefs-about"), "about", id!("prefs-about-words")),
        ],
    ),
];
/// All widgets have a window of their own, but the search leads there too.
const LIBRARY: Page = (
    WIDGETS,
    id!("common-widgets"),
    "library",
    id!("prefs-widgets-words"),
);

fn pages() -> impl Iterator<Item = &'static Page> {
    let listed = GROUPS.iter().flat_map(|(_, pages)| pages.iter());
    listed.chain(std::iter::once(&LIBRARY))
}

/// The pages with settings. Widgets and lines of the log are none, and have their own search.
pub fn searched() -> impl Iterator<Item = usize> {
    pages()
        .map(|p| p.0)
        .filter(|id| ![WIDGETS, LOG].contains(id))
}

/// Name and symbol of a page.
pub fn page_name(id: usize) -> (&'static str, &'static str) {
    let page = pages().find(|p| p.0 == id);
    page.map_or(("", ""), |p| (language::text(p.1), p.2))
}

pub fn is_open(s: &Deck) -> bool {
    !(2..SETUP).contains(&s.panel) && s.panel != WIDGETS
}

pub fn open(s: &mut Deck) {
    go(s, PREFS)
}

/// Turn to a page.
pub fn go(s: &mut Deck, id: usize) {
    if id == WIDGETS {
        return library(s);
    }
    shortcuts::begin(s);
    s.font_menu.close();
    s.finder.clear();
    if id == THEMES {
        themes::begin(s)
    }
    s.panel = id;
    // The other profiles too.
    backup_ui::settle(s);
    others::settle(s);
    // The log is there with the first picture, and gone when its page is.
    support::poll(s);
}

/// The key a page is drawn under.
pub fn root(id: usize) -> String {
    format!("prefs-page-{id}")
}

/// Everything the search can find. It draws every page to read it, so this waits for a search.
pub fn entries(s: &Deck, k: &Kit, w: f32, h: f32) -> Vec<finder::Entry> {
    let mut all = Vec::new();
    for &(id, name, _, words) in pages() {
        all.push(finder::Entry {
            name: language::text(name).into(),
            section: String::new(),
            words: language::text(words).into(),
            place: finder::Place {
                page: id,
                above: String::new(),
                key: String::new(),
            },
        });
        if searched().any(|page| page == id) {
            all.extend(finder::read(id, &root(id), || {
                content(s, k, id, w, h, &mut Vec::new())
            }))
        }
    }
    all
}

/// The keys to show Displays belong to that page.
fn page(s: &Deck) -> usize {
    if s.panel == SETUP { 0 } else { s.panel }
}

/// One page in the list, with what needs attention at its end.
fn entry(s: &Deck, id: usize, name: &'static str, glyph: &str, on: bool) -> El {
    let c = ui(if on { 0.98 } else { 0.81 });
    let line = row().w_full().h(35.).center_y().gap(12.).px(12.);
    // Otherwise the search would have the keyboard from the start, with a blinking caret.
    let line = if on { line.autofocus() } else { line };
    let news = id == UPDATES && s.release.available().is_some();
    let end = match id {
        LOG => badge("prefs-problems", support::problems(s).len()),
        CONNECTIONS => badge("prefs-broken", connections::broken(s)),
        _ => news.then(|| {
            el().size(9., 9.)
                .radius(5.)
                .fill(brand())
                .key("prefs-update-dot")
        }),
    };
    controls::navigation(line, on)
        .child(icons::symbol(glyph, 18., c))
        .child(label(language::text(name), 14., c))
        .children(end.map(|end| row().grow(1.).center_y().child(el().grow(1.)).child(end)))
        .role("button")
        .label(language::text(name))
        // The end of the id is the same in every language.
        .key(format!("prefs-{}", name.rsplit('-').next().unwrap_or(name)))
        .on_press(move |s: &mut Deck| go(s, id))
}

pub fn dialog(s: &Deck, k: &Kit, ww: f32, hh: f32, layer: &mut Vec<El>) {
    if !is_open(s) {
        return;
    }
    let (w, h) = ((ww - 48.).min(1120.), (hh - 48.).min(740.));
    let here = page(s);
    let inner = w - NAV - 2. * PAD;
    let room = h - 72. - 12.;
    let searching = s.finder.on(s.panel);
    let found = if searching {
        let all = entries(s, k, inner, room);
        finder::matches(all, s.finder.text(s.panel), |id| page_name(id).0)
    } else {
        Vec::new()
    };
    let name = if searching {
        t!("prefs-search-results")
    } else {
        page_name(here).0
    };
    let mut nav = col().w(NAV).h_full().px(12.).fill(ui(0.23)).gap(4.).child(
        row().h(72.).px(12.).center_y().child(
            text(t!("prefs-title"))
                .font(TextStyle::new(17., 600.))
                .color(ui(0.97)),
        ),
    );
    nav = nav.child(finder::field(s, k, &found).mt(-8.).mb(-9.));
    // Reaches the edges, so that the ring around an entry is not cut off.
    let mut pages = col()
        .w(NAV)
        .ml(-12.)
        .px(12.)
        .pb(12.)
        .gap(1.)
        .grow(1.)
        .min_h(0.)
        .key("prefs-pages")
        .scroll(rune::ScrollSpec::default());
    for (title, group) in GROUPS {
        pages = pages.child(
            muted(language::text(title))
                .font(TextStyle::new(12., 600.))
                .px(12.)
                .pt(9.)
                .pb(3.),
        );
        for &(id, name, glyph, _) in group {
            let on = id == here && !searching;
            pages = pages.child(entry(s, id, name, glyph, on))
        }
    }
    nav = nav.child(pages);
    let mut pane = if searching {
        finder::results(s, &found, inner, k).key("prefs-results")
    } else {
        content(s, k, here, inner, room, layer).key(root(here))
    };
    if let Some(place) = s.finder.found.as_ref().filter(|p| p.page == here) {
        finder::mark(&mut pane, place)
    }
    let clear = searching.then(|| {
        controls::action(k, t!("common-clear-search"), |s| s.finder.clear())
            .key("prefs-search-clear")
    });
    let tools = (here == LOG && !searching)
        .then(|| margo_ui_support::log_tools(s, inner, k))
        .flatten();
    let side = col()
        .w(w - NAV)
        .h_full()
        .px(PAD)
        .child(
            row()
                .h(72.)
                .w_full()
                .center_y()
                .child(text(name).font(TextStyle::new(22., 600.)).color(ui(0.98)))
                .child(el().grow(1.))
                .children(clear)
                .children(tools.map(|t| t.mr(12.)))
                .child(
                    controls::icon_button(t!("common-close"), "close", ui(0.9))
                        .size(34., 34.)
                        .mr(-10.)
                        .key("prefs-close")
                        .on_press(close),
                ),
        )
        .child(
            el().w(inner)
                .grow(1.)
                .min_h(0.)
                .key("prefs-page-room")
                // Wider than its content, so that the ring around a control is not cut off.
                .child(pane.w(inner + 2. * RING).ml(-RING).px(RING)),
        );
    rune_kit::Dialog::new("prefs", t!("prefs-title"))
        .open(true)
        .width(w)
        .height(h)
        .header(false)
        .layer_margin(24.)
        .on_close(close)
        .child(
            row()
                .w(w)
                .h(h)
                .radius(18.)
                .clip_rounded(18.)
                .child(nav)
                .child(side)
                .child(
                    el().absolute(0., 0.)
                        .size(w, h)
                        .radius(18.)
                        .border(1., ui(0.38))
                        .inert(),
                ),
        )
        .build(k, layer);
    release_ui::dialogs(s, k, layer);
    shortcuts::dialog(s, k, layer);
    backup_ui::dialog(s, k, ww, hh, layer);
    connections::dialogs(s, k, ww, hh, layer);
    margo_ui_support::report_dialog(s, k, ww, hh, layer);
    margo_ui_support::licenses_dialog(s, k, ww, hh, layer);
}

/// How many things are wrong now, unless nothing is.
fn badge(key: &str, count: usize) -> Option<El> {
    let badge = el()
        .size(20., 20.)
        .center()
        .radius(10.)
        .fill(brand())
        .key(key.to_owned())
        .label(t!("support-problems", count = count))
        .child(label(count.to_string(), 12., ink(0.17)));
    (count > 0).then_some(badge)
}

fn scrolling(w: f32) -> El {
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(10.)
        .scroll(rune::ScrollSpec::default())
}

fn content(s: &Deck, k: &Kit, page: usize, w: f32, h: f32, layer: &mut Vec<El>) -> El {
    match page {
        THEMES => themes::page(s, w, h, k),
        0 => displays(s, w, k),
        1 => look(s, w, k, layer),
        SAVERS => scrolling(w).child(strip::page(s, w, k)),
        CONNECTIONS => connections::panel(s, w, k).h_full(),
        PROFILES => automation::page(s, w, k, layer),
        SHORTCUTS => shortcuts::page(s, w, k),
        GALLERY => others::page(s, w, k),
        BACKUP => backup_ui::page(s, w, h, k),
        LOG => margo_ui_support::log_page(s, w, h, k),
        UPDATES => release_ui::page(s, w, k),
        ABOUT => margo_ui_support::about_page(s, w, k),
        _ => general(s, w, k),
    }
}

fn general(s: &Deck, w: f32, k: &Kit) -> El {
    let mut pane = scrolling(w).child(startup::settings(s, w, k));
    if s.access.tips & 2 == 0 {
        pane = pane.child(access::tip(s, k, 2))
    }
    pane.child(controls::section(t!("prefs-window")).mt(14.))
        .child(group(
            w,
            vec![
                also(languages::setting(k), t!("prefs-language-words")),
                also(
                    setting(
                        t!("prefs-window-colors"),
                        "",
                        controls::choice(
                            k,
                            "editor-mode",
                            &[t!("common-dark"), t!("common-light"), t!("common-system")],
                            s.options.colors as usize,
                            |s, v| {
                                flair::spill(s);
                                s.options.colors = v as u8
                            },
                        ),
                    ),
                    t!("prefs-window-colors-words"),
                ),
                also(logo::setting(k), t!("prefs-logo-words")),
            ],
        ))
        .child(controls::section(t!("prefs-access")).mt(14.))
        .child(access::settings(s, w, k))
        .child(el().h(16.))
}

/// Use another display. What it shows moves along, except to the main one: there it would
/// cover the desktop all of a sudden.
fn pick_display(s: &mut Deck, i: usize) {
    if s.selected == i && s.setup.pending_output.is_none() {
        return;
    }
    let on = output::requested(s);
    s.setup.pending_output = None;
    s.selected = i;
    s.status.clear();
    stop(s);
    layout::follow(s);
    if on && !s.displays[i].primary {
        start(s)
    }
}

fn display_title(s: &Deck, i: usize) -> String {
    let known = s.display_titles.get(i).cloned();
    known.unwrap_or_else(|| t!("window-display-number", number = i + 1))
}

/// The displays as they stand on the desk. The chosen one shows the open screen.
fn desk(s: &Deck, w: f32, h: f32) -> El {
    let all: Vec<[f32; 4]> = s
        .displays
        .iter()
        .map(|d| {
            let (x, y) = d.position;
            [x as f32, y as f32, d.size.0 as f32, d.size.1 as f32]
        })
        .collect();
    let low = |i: usize| all.iter().map(|r| r[i]).fold(f32::MAX, f32::min);
    let high = |i: usize| all.iter().map(|r| r[i] + r[i + 2]).fold(f32::MIN, f32::max);
    let (left, top) = (low(0), low(1));
    let (tw, th) = (high(0) - left, high(1) - top);
    let f = ((w - 80.) / tw).min((h - 48.) / th);
    let (ox, oy) = ((w - tw * f) / 2., (h - th * f) / 2.);
    let mut stage = el().size(w, h).radius(14.).fill(ui(0.23));
    for (i, r) in all.iter().enumerate() {
        let on = i == s.selected;
        let name = display_title(s, i);
        let (dw, dh) = ((r[2] * f - 6.).max(30.), (r[3] * f - 6.).max(18.));
        let mut inside = el().size(dw, dh).radius(8.).clip_rounded(8.);
        if on {
            let (long, high) = layout::shape(s.tall);
            let f = (dw / long).min(dh / high);
            let (pw, ph) = (long * f, high * f);
            inside = inside
                .fill(ink(0.04))
                .center()
                .child(layout::thumbnail(s, s.page, pw, ph, "desk"))
        } else {
            inside = inside.fill(ui(0.33)).center().child(
                col()
                    .center()
                    .gap(2.)
                    .child(
                        label(name.clone(), 13., ui(0.92))
                            .max_w(dw - 12.)
                            .truncate_fade(),
                    )
                    .child(if dh > 60. {
                        muted(format!("{} × {}", r[2], r[3]))
                    } else {
                        el()
                    }),
            )
        }
        stage = stage.child(
            el().absolute(ox + (r[0] - left) * f + 3., oy + (r[1] - top) * f + 3.)
                .size(dw, dh)
                .radius(8.)
                .key(format!("desk{i}"))
                .role("button")
                .label(name)
                .focusable(true)
                .clickable()
                .child(inside)
                .child(
                    el().absolute(0., 0.)
                        .size(dw, dh)
                        .radius(8.)
                        .inert()
                        .border(
                            if on { 2.5 } else { 1. },
                            if on { controls::mark() } else { ui(0.5) },
                        ),
                )
                .on_press(move |s: &mut Deck| pick_display(s, i)),
        )
    }
    stage
}

fn displays(s: &Deck, w: f32, k: &Kit) -> El {
    let mut pane = scrolling(w);
    if s.displays.is_empty() {
        pane = pane.child(group(
            w,
            vec![setting(
                t!("prefs-no-display"),
                t!("prefs-no-display-help"),
                controls::button(t!("prefs-look-again"))
                    .on_press(|s: &mut Deck| refresh(s, rune::displays()))
                    .build(k)
                    .clickable(),
            )],
        ))
    } else {
        let d = &s.displays[s.selected];
        let mut size = format!("{} × {}", d.size.0, d.size.1);
        if let Some(hz) = refresh_rate(d.name.as_deref()) {
            size.push_str(&format!(", {hz} Hz"))
        }
        let help = if d.primary {
            t!("prefs-display-main")
        } else if s.displays.len() > 1 {
            t!("prefs-display-other")
        } else {
            t!("prefs-display-only")
        };
        let about = row()
            .w(w)
            .min_h(62.)
            .py(9.)
            .gap(20.)
            .center_y()
            .child(
                col()
                    .gap(3.)
                    .min_w(0.)
                    .grow(1.)
                    .shrink()
                    .child(
                        row()
                            .w_full()
                            .gap(10.)
                            .center_y()
                            .child(
                                label(display_title(s, s.selected), 15., ui(0.97))
                                    .wrap()
                                    .min_w(0.)
                                    .shrink(),
                            )
                            .child(muted(size)),
                    )
                    .child(muted(help).w_full().wrap()),
            )
            .child(findable(
                controls::button(t!("prefs-display-numbers"))
                    .on_press(identify::show)
                    .build(k)
                    .clickable()
                    .key("identify")
                    .help(commands::tip(s, 12)),
                t!("prefs-display-numbers"),
                t!("prefs-display-numbers-words"),
            ));
        pane = pane.child(findable(
            col().w(w).gap(10.).child(desk(s, w, 300.)).child(about),
            t!("prefs-display"),
            t!("prefs-display-words"),
        ));
    }
    if s.access.tips & 1 == 0 {
        pane = pane.child(access::tip(s, k, 1))
    }
    let mut lines = setup::lines(s, k);
    lines.push(strip::away(s, k));
    lines
        .extend(strip::needs(s, k).map(|line| findable(line, t!("needs-side"), t!("needs-words"))));
    let quick = col()
        .w_full()
        .py(12.)
        .gap(2.)
        .child(body(t!("quick-title")))
        .child(muted(t!("quick-help")).w_full().wrap());
    lines.push(findable(quick, t!("quick-title"), ""));
    pane.child(group(w, lines)).child(el().h(16.))
}

fn look(s: &Deck, w: f32, kit: &Kit, layer: &mut Vec<El>) -> El {
    type Pick = fn(&mut options::Options) -> &mut u8;
    let tab = |key: &str, items: &[&str], pick: Pick| {
        let now = *pick(&mut s.options.clone());
        let cards = key == "surface";
        controls::choice(kit, key, items, now as usize, move |s, v| {
            *pick(&mut s.options) = v as u8;
            if cards && s.options.cards == options::STUDIO {
                s.theme = studio::VIOLET
            }
        })
    };
    let mut colors = row().center_y().gap(9.);
    for i in 0..8 {
        let name = studio::accent_name(i);
        let on = s.custom.rgb.is_none() && s.theme == i;
        let mut dot = el()
            .size(29., 29.)
            .radius(15.)
            .center()
            .child(el().size(21., 21.).radius(11.).fill(studio::accent(i)));
        if on {
            dot = dot.border(2., controls::mark())
        }
        colors = colors.child(
            dot.role("button")
                .label(t!("prefs-accent-name", name = name))
                .help(if on {
                    t!("prefs-accent-selected", name = name)
                } else {
                    name.into()
                })
                .focusable(true)
                .clickable()
                .hover(controls::mark().alpha(0.1))
                .press(controls::mark().alpha(0.2))
                .on_press(move |s: &mut Deck| {
                    s.theme = i;
                    appearance::choose(s, None)
                }),
        )
    }
    let colors = colors
        .child(controls::action(kit, t!("common-custom"), appearance::open).key("custom-color"))
        .child(if let Some(c) = s.custom.color() {
            el().size(21., 21.)
                .radius(11.)
                .fill(c)
                .border(1., ui(0.55))
                .help(rune_kit::Hsv::from_color(c).hex())
        } else {
            el()
        });
    let mut basics = vec![
        also(
            setting(t!("style-accent-color"), "", colors),
            t!("prefs-accent-words"),
        ),
        also(
            extras::wallpaper_settings(s, kit),
            t!("prefs-background-words"),
        ),
        also(studio::picker(s, kit, layer), t!("prefs-font-words")),
    ];
    let card = also(
        setting(
            t!("prefs-surface"),
            "",
            tab(
                "surface",
                &[
                    t!("prefs-surface-as-set"),
                    t!("common-none"),
                    t!("prefs-surface-card"),
                    t!("prefs-surface-studio"),
                ],
                |o| &mut o.cards,
            ),
        ),
        t!("prefs-surface-words"),
    );
    basics.push(card);
    let finer = vec![
        also(
            setting(
                t!("prefs-corners"),
                "",
                tab(
                    "rounding",
                    &[
                        t!("prefs-corners-rounded"),
                        t!("prefs-corners-compact"),
                        t!("prefs-corners-soft"),
                    ],
                    |o| &mut o.corners,
                ),
            ),
            t!("prefs-corners-words"),
        ),
        also(
            setting(
                t!("prefs-tint"),
                "",
                tab(
                    "tint",
                    &[
                        t!("prefs-tint-subtle"),
                        t!("prefs-tint-neutral"),
                        t!("prefs-tint-rich"),
                    ],
                    |o| &mut o.tint,
                ),
            ),
            t!("prefs-tint-words"),
        ),
        also(
            setting(
                t!("prefs-gaps"),
                "",
                tab(
                    "gaps",
                    &[
                        t!("common-standard"),
                        t!("common-tight"),
                        t!("prefs-gaps-wide"),
                    ],
                    |o| &mut o.gaps,
                ),
            ),
            t!("prefs-gaps-words"),
        ),
        also(
            setting(
                t!("prefs-animation"),
                "",
                controls::choice_action(
                    kit,
                    "chart-speed",
                    &[
                        t!("common-off"),
                        t!("prefs-animation-slow"),
                        t!("common-normal"),
                        t!("prefs-animation-fast"),
                    ],
                    s.chart_settings.speed as usize,
                    |s, i| {
                        charts::motion::Settings {
                            speed: charts::motion::Speed::ALL[i],
                            ..s.chart_settings
                        }
                        .apply(s)
                    },
                ),
            ),
            t!("prefs-animation-words"),
        ),
        setting(
            t!("prefs-end-markers"),
            t!("prefs-end-markers-help"),
            controls::toggle(t!("prefs-end-markers-label"), s.chart_settings.markers)
                .on_toggle(|s: &mut Deck| {
                    charts::motion::Settings {
                        markers: !s.chart_settings.markers,
                        ..s.chart_settings
                    }
                    .apply(s)
                })
                .build(kit)
                .key("chart-markers"),
        ),
    ];
    let open = s.finder.finer || finder::reading();
    let fold = row()
        .w_full()
        .min_h(56.)
        .py(9.)
        .gap(12.)
        .center_y()
        .radius(10.)
        .role("button")
        .label(t!("prefs-finer"))
        .expanded(open)
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .child(icons::symbol("disclosure", 16., ui(0.82)).rotate(if open {
            std::f32::consts::PI
        } else {
            0.
        }))
        .child(body(t!("prefs-finer")))
        .child(muted(t!("prefs-finer-help")).min_w(0.).shrink().wrap())
        .key("look-finer")
        .on_press(|s: &mut Deck| s.finder.finer = !s.finder.finer);
    let page = scrolling(w)
        .child(shown(s, w))
        .child(group(w, basics))
        .child(findable(fold, t!("prefs-finer"), ""));
    if open {
        page.child(group(w, finer).key(FINER))
    } else {
        page
    }
    .child(el().h(16.))
}

/// The key of the settings that Own style folds away.
pub const FINER: &str = "look-details";

/// Opens what hides a setting on its page.
pub fn unfold(s: &mut Deck, place: &finder::Place) {
    s.finder.finer = place.above == FINER;
    automation::unfold(s, &place.above)
}

/// The screen that the style is shown on: one without a theme, and the open one if it can be.
fn styled(s: &Deck) -> Option<usize> {
    let plain = |p: &usize| themes::of(s, *p).is_none();
    std::iter::once(s.page)
        .chain(0..s.layouts.len())
        .find(plain)
}

/// How the style looks now, and which screens have it.
fn shown(s: &Deck, w: f32) -> El {
    let found = styled(s);
    let p = found.unwrap_or(s.page);
    let (long, high) = layout::shape(s.tall);
    let f = (w / long).min(248. / high);
    let picture = themes::trying(None, || {
        layout::thumbnail(s, p, long * f, high * f, "style")
    });
    let name = display_name(s, p);
    let count = (0..s.layouts.len())
        .filter(|&p| themes::of(s, p).is_some())
        .count();
    let text = if found.is_none() {
        t!("prefs-style-none", name = name)
    } else {
        let whose = if count == 0 {
            t!("prefs-style-all")
        } else {
            t!("prefs-style-some")
        };
        format!("{} {whose}", t!("prefs-style-shown", name = name))
    };
    col()
        .w(w)
        .gap(10.)
        .child(
            el().w(w).center().child(
                el().radius(12.)
                    .border(1.5, ui(0.45))
                    .child(picture.radius(12.).clip_rounded(12.)),
            ),
        )
        .child(muted(text).w_full().wrap())
}

pub fn search_scene(s: &mut Deck, text: &str) {
    open(s);
    *s.finder.edit(PREFS) = rune::TextEdit::new(text)
}
