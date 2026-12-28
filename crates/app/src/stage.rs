//! The main window: screens on the left, the open screen in the middle with more widgets under
//! it, and settings on the right. Everything else opens on top of it.
use super::*;

pub const TOP: f32 = 68.;
pub const LEFT: f32 = 232.;
pub const PAD: f32 = 20.;

/// Widths of the two side columns.
pub fn columns() -> (f32, f32) {
    (LEFT, controls::SIDE + 2. * PAD)
}

/// The room that the widgets under the screen need.
const SHELF: f32 = 330.;
/// The line under the screen.
const STATUS: f32 = 68.;

/// The open screen without its frame, for a window of this size.
pub fn preview_size(ww: f32, hh: f32, tall: bool) -> (f32, f32) {
    let (left, right) = columns();
    let room = ww - left - right - 2. * EDGE - 2. * BEZEL;
    let high = hh - TOP - STATUS - 2. * BEZEL;
    // A tall screen stands beside the widgets, a wide one above them.
    let (room, high) = if tall {
        (room * 0.4, high)
    } else {
        (room, high - SHELF)
    };
    let (w, h) = layout::shape(tall);
    let u = (room.max(120.) / w).min(high.max(80.) / h).min(0.75);
    (w * u, h * u)
}

/// The room beside the middle column.
const EDGE: f32 = 24.;
pub const BEZEL: f32 = 8.;

pub fn line() -> Color {
    ui(0.34)
}

/// A button that is only text.
pub fn quiet(name: &str, c: Color) -> El {
    el().h(34.)
        .px(10.)
        .center()
        .radius(9.)
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .clickable()
        .hover(controls::mark().alpha(0.08))
        .press(controls::mark().alpha(0.16))
        .child(label(name, 14., c))
}

pub fn view(s: &Deck, kit: &Kit, ww: f32, hh: f32, layer: &mut Vec<El>) -> El {
    let (_, right) = columns();
    row()
        .w_full()
        .h_full()
        .fill(ui(0.268))
        .child(sidebar(s, kit, layer))
        .child(middle(s, kit, ww, hh))
        .child(el().w(1.).h_full().fill(line()))
        .child(side::view(s, kit, right - 1., layer))
}

pub fn sidebar(s: &Deck, kit: &Kit, layer: &mut Vec<El>) -> El {
    let mut list = col()
        .key("screen-list")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(rune::ScrollSpec::default());
    for p in 0..s.layouts.len() {
        list = list.child(s.sidebar.row(entry(s, p), p, p == s.page))
    }
    // Which screens there are depends on the profile, so it stands above them.
    let picker = (s.profiles.choices().count() > 1).then(|| profiles::sidebar(s, kit, layer));
    let side = col()
        .w(LEFT)
        .h_full()
        .px(16.)
        .fill(ui(0.23))
        .child(
            row()
                .h(TOP)
                .w_full()
                .px(6.)
                .center_y()
                .gap(10.)
                .window_drag()
                .child(logo::mark())
                .child(
                    text("Margo")
                        .font(TextStyle::new(18., 600.))
                        .color(ui(0.97)),
                ),
        )
        .children(picker)
        .child(
            row()
                .w_full()
                .h(32.)
                .pl(6.)
                .mb(4.)
                .center_y()
                .justify_between()
                .child(muted(t!("common-screens")))
                .child(
                    controls::icon_button(t!("screens-add"), "plus", ui(0.95))
                        .key("add-screen")
                        .help(commands::tip(s, 2))
                        .on_press(|s: &mut Deck, tx: &mut Tx| {
                            create_screen(s, tx);
                            commands::clicked(s, 2)
                        }),
                ),
        )
        .child(screens::Sidebar::viewport(list));
    side.child(
        controls::navigation(
            row().w_full().h(42.).center_y().gap(12.).px(10.),
            prefs::is_open(s),
        )
        .mt(8.)
        .mb(16.)
        .child(icons::symbol("setup", 18., ui(0.9)))
        .child(body(t!("prefs-title")))
        .key("preferences")
        .role("button")
        .label(t!("prefs-title"))
        .help(commands::tip(s, 17))
        .on_press(|s: &mut Deck| {
            prefs::open(s);
            commands::clicked(s, 17)
        }),
    )
}

/// One screen in the list, drawn small.
pub fn entry(s: &Deck, p: usize) -> El {
    let here = p == s.page;
    let name = display_name(s, p);
    let wide = LEFT - 32. - 12.;
    let (w, h) = if s.tall {
        // Beside the name, as high as the row.
        let h = screens::ROW - 16.;
        (h * 0.28125, h)
    } else {
        (wide, wide * 0.28125)
    };
    let mut card = if s.tall { row().center_y() } else { col() }
        .w_full()
        .h(screens::ROW - 4.)
        .mb(4.)
        .padding(6.)
        .gap(6.)
        .radius(12.)
        .key(screens::row_key(s, p))
        .role("button")
        .label(name.clone())
        .focusable(true)
        .feedback()
        .hover(controls::mark().alpha(0.05))
        .press(controls::mark().alpha(0.1))
        .child(
            if s.sidebar.shows(p) {
                layout::thumbnail(s, p, w, h, "side")
            } else {
                el().size(w, h)
            }
            .radius(7.)
            .clip_rounded(7.),
        )
        .child(
            if s.tall {
                row().grow(1.).min_w(0.)
            } else {
                row().w_full()
            }
            .px(4.)
            .child(
                if here {
                    label(name.clone(), 13.5, ui(0.97))
                } else {
                    label(name.clone(), 13.5, ui(0.76))
                }
                .shrink()
                .min_w(0.)
                .truncate_fade()
                .help_when_truncated(name),
            ),
        );
    if here {
        card = card.fill(ui(0.325))
    }
    if p < 9 {
        card = card.help(format!("{} + {}", setup::MOD, p + 1))
    }
    if s.screen_hover == Some(p) && s.layouts.len() > 1 && !s.sidebar.dragging() {
        card = card.child(
            controls::icon_button(t!("commands-remove-screen"), "trash", ink(1.))
                .size(26., 26.)
                .absolute(wide - 24., 10.)
                .fill(ink(0.).alpha(0.62))
                .key(format!("trash-{p}"))
                .help(commands::tip(s, 23))
                .on_press(move |s: &mut Deck| confirm_remove(s, p)),
        )
    }
    card.on_hover_change(move |s: &mut Deck, over, _| {
        if over {
            s.screen_hover = Some(p)
        } else if s.screen_hover == Some(p) {
            s.screen_hover = None
        }
    })
    .on_secondary_press(move |s: &mut Deck, point, tx| {
        tx.focus("widget-actions-item0", true);
        layout::screen_menu(s, p, point)
    })
    .on_press(move |s: &mut Deck| {
        s.remove = None;
        s.panel = p + 2;
        select_page(s, p);
        layout::select(s, layout::NONE)
    })
}

pub fn middle(s: &Deck, kit: &Kit, ww: f32, hh: f32) -> El {
    let (w, h) = preview_size(ww, hh, s.tall);
    let room = ww - columns().0 - columns().1 - 2. * EDGE;
    let p = s.page;
    let name = display_name(s, p);
    let step = |name: &str, key: &str, on: bool, tip: String, f: fn(&mut Deck)| {
        let button = controls::icon_button(name, key, ui(0.95))
            .size(36., 36.)
            .key(key.to_owned());
        if on {
            button.help(tip).on_press(f)
        } else {
            controls::interactive(button, true).opacity(0.45)
        }
    };
    let bar = row()
        .h(TOP)
        .w_full()
        .center_y()
        .gap(4.)
        .window_drag()
        .child(
            text(name.clone())
                .font(TextStyle::new(22., 600.))
                .color(ui(0.98))
                .shrink()
                .min_w(0.)
                .truncate_fade()
                .help_when_truncated(name),
        )
        .child(
            controls::icon_button(t!("commands-rename-screen"), "pen", ui(0.82))
                .size(34., 34.)
                .key("rename-screen")
                .help(commands::tip(s, 10))
                .on_press(move |s: &mut Deck| screens::begin(s, p)),
        )
        .child(el().grow(1.))
        .child(step(
            t!("common-undo"),
            "undo",
            s.edit.can_undo(p),
            commands::tip(s, 6),
            layout::undo,
        ))
        .child(step(
            t!("common-redo"),
            "redo",
            s.edit.can_redo(p),
            t!("common-redo").into(),
            layout::redo,
        ));
    let frame = el()
        .size(w + 2. * BEZEL, h + 2. * BEZEL)
        .center()
        .radius(18.)
        .fill(ink(0.05))
        .border(1.5, if LIGHT.get() { ink(0.6) } else { ui(0.5) })
        .child(
            screen(s, w, h, true)
                .key("screen-preview")
                .clip_rounded(6.)
                .children(layout::free_space(s, w, h)),
        );
    let frame = kit.elevate(frame, &kit.elevation.raised);
    let pane = col().w(ww - columns().0 - columns().1).h_full().px(EDGE);
    if s.tall {
        let beside = room - w - 2. * BEZEL - 28.;
        return pane.child(bar).child(
            row()
                .w_full()
                .grow(1.)
                .min_h(0.)
                .gap(28.)
                .child(col().h_full().pb(24.).child(frame))
                .child(
                    col()
                        .w(beside)
                        .h_full()
                        .min_h(0.)
                        .child(status(s, kit, beside))
                        .child(el().w_full().h(1.).fill(line()))
                        .child(layout::shelf(s, beside, kit)),
                ),
        );
    }
    pane.child(bar)
        .child(row().w_full().justify_center().child(frame))
        .child(status(s, kit, room))
        .child(el().w_full().h(1.).fill(line()))
        .child(layout::shelf(s, room, kit))
}

/// Whether the display shows the widgets, which one it is, and the theme of the screen.
pub fn status(s: &Deck, kit: &Kit, room: f32) -> El {
    let shown = s.displays.get(s.selected);
    let on = output::requested(s);
    let missing = !on && shown.is_none_or(|d| d.id.is_none() && !d.primary);
    let info = match shown {
        Some(d) => format!("{} × {}", d.size.0, d.size.1),
        None => t!("window-no-display").into(),
    };
    let text = if on && !s.active {
        t!("window-overlay-waiting")
    } else {
        t!("window-show-overlay")
    };
    let switch = controls::toggle(t!("window-show-overlay"), on)
        .on_toggle(|s: &mut Deck| {
            startup::toggle_output(s);
            commands::clicked(s, 3)
        })
        .build(kit)
        .key("toggle")
        .help(if s.displays.is_empty() {
            t!("window-overlay-needs-display").into()
        } else {
            commands::tip(s, 3)
        });
    let info = quiet(&info, ui(0.76))
        .key("open-displays")
        .help(t!("window-choose-display"))
        .on_press(|s: &mut Deck| s.panel = 0);
    let show = row()
        .min_h(44.)
        .center_y()
        .gap(12.)
        .child(body(text).shrink().min_w(0.).wrap())
        .child(controls::interactive(switch, missing))
        .child(info);
    let theme = themes::button(s, kit);
    // Two lines where the room is narrow.
    if room < 560. {
        col().w_full().py(10.).gap(6.).child(show).child(theme)
    } else {
        row()
            .w_full()
            .h(STATUS)
            .center_y()
            .justify_between()
            .gap(14.)
            .child(show)
            .child(theme)
    }
}

pub fn heading(t: &str) -> El {
    text(t.to_owned())
        .font(TextStyle::new(20., 600.))
        .color(ui(0.98))
}

#[cfg(test)]
mod tests;
