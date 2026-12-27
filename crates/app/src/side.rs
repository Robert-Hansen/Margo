//! The right side of the main window: the settings of the selected widget, or of the screen
//! itself while no widget is selected.
use super::*;
use stage::{PAD, TOP, heading, line};

pub fn view(s: &Deck, kit: &Kit, w: f32, layer: &mut Vec<El>) -> El {
    let pane = col().w(w).h_full().px(PAD - 0.5).child(
        row()
            .h(TOP)
            .w_full()
            .center_y()
            .window_drag()
            .child(el().grow(1.))
            .child(chrome()),
    );
    let i = s.edit.selected;
    match s.layouts[s.page].get(i) {
        Some(r) => widget(s, pane, i, r.kind, kit, layer),
        None => screen(s, pane, kit),
    }
}

fn tool(name: &str, glyph: &str, key: &str) -> El {
    let danger = glyph == "trash";
    let c = if danger {
        oklcha(0.76, 0.13, 25., 1.)
    } else {
        ui(0.9)
    };
    controls::icon_button(name, glyph, c)
        .size(34., 34.)
        .key(key.to_owned())
}

fn head(title: &str, tools: [El; 3]) -> El {
    row()
        .w_full()
        .h(40.)
        .center_y()
        .gap(2.)
        .child(
            heading(title)
                .shrink()
                .min_w(0.)
                .truncate_fade()
                .help_when_truncated(title.to_owned()),
        )
        .child(el().grow(1.))
        .children(tools)
}

fn widget(s: &Deck, pane: El, i: usize, kind: usize, kit: &Kit, layer: &mut Vec<El>) -> El {
    let page = s.page;
    let tools = [
        tool(t!("editor-swap"), "swap", "widget-swap")
            .on_press(move |s: &mut Deck| prefs::swap(s, i)),
        tool(t!("common-duplicate"), "copy", "widget-duplicate")
            .help(commands::tip(s, 24))
            .on_press(move |s: &mut Deck| layout::duplicate(s, i)),
        tool(t!("common-remove"), "trash", "remove")
            .on_press(move |s: &mut Deck| layout::remove(s, i)),
    ];
    pane.child(head(layout::name(kind), tools))
        .child(layout::tabs(s))
        .child(
            col()
                .key(format!("inspector-{page}-{i}-{}", s.edit.styling))
                .w_full()
                .grow(1.)
                .min_h(0.)
                .scroll(rune::ScrollSpec::default())
                .child(controls::beside(|| {
                    layout::inspector(s, controls::SIDE, kit, layer)
                }))
                .children((!s.edit.styling).then(|| layout::stack_settings(s, i, kit)))
                .child(el().h(20.)),
        )
}

/// When the open screen comes up without anybody choosing it.
fn opens(s: &Deck) -> String {
    let names = [t!("scenes-when-game"), t!("scenes-when-call")];
    let when: Vec<_> = names
        .into_iter()
        .zip(&s.scenes.scenes)
        .filter(|(_, v)| v.on && v.screen == Some(s.page))
        .map(|(name, _)| name)
        .collect();
    if when.is_empty() {
        t!("editor-opens-never").into()
    } else {
        when.join("\n")
    }
}

fn screen(s: &Deck, pane: El, kit: &Kit) -> El {
    let p = s.page;
    let w = controls::SIDE;
    let mut tools = [
        tool(t!("commands-rename-screen"), "pen", "screen-rename")
            .help(commands::tip(s, 10))
            .on_press(move |s: &mut Deck| screens::begin(s, p)),
        tool(t!("commands-duplicate-screen"), "copy", "screen-duplicate")
            .help(commands::tip(s, 11))
            .on_press(move |s: &mut Deck, tx: &mut Tx| screens::duplicate(s, p, tx)),
        tool(t!("commands-remove-screen"), "trash", "screen-remove")
            .help(commands::tip(s, 23))
            .on_press(move |s: &mut Deck| confirm_remove(s, p)),
    ];
    // The last screen stays.
    if s.layouts.len() == 1 {
        tools[2] = el()
    }
    let title = |t: &str| label(t, 13.5, ui(0.95));
    let theme = col()
        .w_full()
        .gap(9.)
        .py(12.)
        .child(title(t!("common-theme")))
        .child(
            layout::thumbnail(s, p, w, w * 0.28125, "aside")
                .radius(10.)
                .clip_rounded(10.),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(10.)
                .child(body(themes::title(themes::of(s, p))))
                .child(
                    controls::action(kit, t!("editor-change-theme"), themes::open)
                        .key("change-theme"),
                ),
        );
    let when = row()
        .w_full()
        .py(12.)
        .center_y()
        .justify_between()
        .gap(10.)
        .child(
            col()
                .gap(2.)
                .min_w(0.)
                .shrink()
                .child(title(t!("editor-opens-by-itself")))
                .child(muted(opens(s)).wrap()),
        )
        .child(
            controls::action(kit, t!("common-change"), |s| prefs::go(s, PROFILES))
                .key("change-opens"),
        );
    let mut widgets = col()
        .w_full()
        .pt(12.)
        .child(title(t!("editor-widgets-here")).mb(4.));
    if s.layouts[p].is_empty() {
        widgets = widgets.child(muted(t!("editor-widgets-none")).w_full().wrap())
    }
    for (i, r) in s.layouts[p].iter().enumerate() {
        let name = layout::name(r.kind);
        widgets = widgets.child(
            row()
                .w_full()
                .h(38.)
                .center_y()
                .justify_between()
                .radius(9.)
                .key(format!("screen-widget-{i}"))
                .role("button")
                .label(name)
                .focusable(true)
                .clickable()
                .hover(controls::mark().alpha(0.06))
                .press(controls::mark().alpha(0.12))
                .child(body(name).shrink().min_w(0.).truncate_fade())
                .child(icons::symbol("right", 14., ui(0.76)))
                .on_press(move |s: &mut Deck| layout::select(s, i)),
        )
    }
    let rule = || el().w_full().h(1.).fill(line());
    pane.child(head(&display_name(s, p), tools))
        .child(
            col()
                .key(format!("screen-{p}"))
                .w_full()
                .grow(1.)
                .min_h(0.)
                .scroll(rune::ScrollSpec::default())
                .child(theme)
                .child(rule())
                .child(when)
                .child(rule())
                .child(widgets)
                .child(el().h(12.)),
        )
        .child(
            controls::button(t!("commands-export-screen"))
                .control_size(rune_kit::ControlSize::Large)
                .on_press(move |s: &mut Deck, tx: &mut Tx| {
                    pack::save(s, tx, pack::What::Screens(vec![(s.profile, p)]))
                })
                .build(kit)
                .clickable()
                .w_full()
                .my(14.)
                .key("screen-export"),
        )
}
