//! Display themes. Every screen can have its own: a background, a palette, a card and its own
//! drawing for the sensors and the clock. A screen without one keeps the look from Own style.
pub use margo_ui_board::themes::*;
pub use margo_ui_board::themes::{accent, shows};
pub use motion::moving;

use super::*;
use rune::{LineCap, Shape, canvas};
use std::collections::BTreeSet;

/// Open the page for the screen that is shown.
pub fn open(s: &mut Deck) {
    s.commands.edit = None;
    begin(s);
    s.panel = THEMES
}

pub fn begin(s: &mut Deck) {
    let id = s.names[s.page];
    s.theming = Draft {
        pick: s.looks.get(&id).copied(),
        ticks: BTreeSet::from([id]),
        offset: s.theming.offset,
    }
}

fn ticked(s: &Deck) -> Vec<usize> {
    s.names
        .iter()
        .copied()
        .filter(|id| s.theming.ticks.contains(id))
        .collect()
}

pub fn apply(s: &mut Deck) {
    let ids = ticked(s);
    flair::spill(s);
    for &id in &ids {
        match s.theming.pick {
            Some(theme) => s.looks.insert(id, theme),
            None => s.looks.remove(&id),
        };
    }
    save(s);
    if s.status.is_empty() {
        let screen = if ids.len() == 1 {
            let p = s.names.iter().position(|n| *n == ids[0]).unwrap_or(0);
            display_name(s, p)
        } else {
            t!("themes-screens", count = ids.len())
        };
        let theme = title(s.theming.pick);
        s.status = notices::done(t!("themes-is-on", theme = theme, screen = screen))
    }
}

/// The button beside the display.
pub fn button(s: &Deck, k: &Kit) -> El {
    let theme = of(s, s.page);
    let dot = el()
        .size(12., 12.)
        .radius(6.)
        .fill(theme.map_or(ui(0.62), Theme::sign));
    row()
        .center_y()
        .gap(12.)
        .child(body(t!("common-theme")))
        .child(
            controls::button(title(theme))
                .leading(dot)
                .on_press(open)
                .build(k)
                .clickable()
                .key("open-themes")
                .help(t!("themes-choose")),
        )
}

/// A small display with one widget of each sort.
fn sample(s: &Deck, theme: Option<Theme>, w: f32, h: f32) -> El {
    let version = (
        theme.map(Theme::name),
        s.last,
        s.options,
        s.theme,
        s.custom.rgb,
        s.widget_font.clone(),
        [w.to_bits(), h.to_bits()],
    );
    rune::memo(format!("theme-{}", title(theme)), version, || {
        trying(theme, || layout::sample(s, w, h))
            .inert()
            .a11y_hidden()
    })
}

fn screen_picture(s: &Deck, p: usize, w: f32, h: f32) -> El {
    let theme = if s.theming.ticks.contains(&s.names[p]) {
        s.theming.pick
    } else {
        s.looks.get(&s.names[p]).copied()
    };
    trying(theme, || layout::thumbnail(s, p, w, h, "pick"))
}

pub fn page(s: &Deck, w: f32, h: f32, k: &Kit) -> El {
    let side = 288f32.min(w * 0.4);
    let left = w - side - 32.;
    let columns = if left > 430. { 2 } else { 1 };
    let cw = (left - 8. - 18. * (columns - 1) as f32) / columns as f32;
    let ch = cw * 720. / 2560.;
    let mut gallery = row().w(left).flex_wrap().gap(18.).pl(4.).pt(4.);
    for theme in all().iter().copied().map(Some).chain([None]) {
        let on = s.theming.pick == theme;
        let used: Vec<String> = (0..s.layouts.len())
            .filter(|&p| s.looks.get(&s.names[p]).copied() == theme)
            .map(|p| display_name(s, p))
            .collect();
        let used = match used.len() {
            0 => String::new(),
            1 => used[0].clone(),
            n => t!("themes-screens", count = n),
        };
        let picture = el()
            .size(cw, ch)
            .child(
                el().size(cw, ch)
                    .clip_rounded(10.)
                    .child(sample(s, theme, cw, ch)),
            )
            .child(
                el().absolute(-3., -3.)
                    .size(cw + 6., ch + 6.)
                    .radius(13.)
                    .border(2., controls::mark().alpha(if on { 1. } else { 0. }))
                    .inert(),
            );
        gallery = gallery.child(findable(
            col()
                .w(cw)
                .gap(8.)
                .radius(12.)
                .child(picture)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .justify_between()
                        .gap(8.)
                        .child(body(title(theme)))
                        .child(muted(used).shrink().min_w(0.).truncate_fade()),
                )
                .role("radio")
                .label(title(theme))
                .a11y_selected(on)
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .key(format!("theme-{}", title(theme).to_lowercase()))
                .on_press(move |s: &mut Deck| s.theming.pick = theme),
            title(theme),
            "theme",
        ))
    }
    let mut list = col().w(side).gap(8.);
    for p in 0..s.layouts.len() {
        let seen = screens::near(p as f32 * 68., 68., s.theming.offset, h);
        let id = s.names[p];
        let on = s.theming.ticks.contains(&id);
        let name = display_name(s, p);
        list = list.child(
            row()
                .w_full()
                .h(60.)
                .px(12.)
                .gap(12.)
                .center_y()
                .radius(12.)
                .fill(ui(0.29))
                .hover(controls::mark().alpha(0.05))
                .press(controls::mark().alpha(0.1))
                .child(tick(on))
                .child(
                    el().size(118., 33.)
                        .clip_rounded(5.)
                        .children(seen.then(|| screen_picture(s, p, 118., 33.))),
                )
                .child(
                    col()
                        .gap(2.)
                        .min_w(0.)
                        .shrink()
                        .child(body(name.clone()).truncate_fade())
                        .child(muted(title(s.looks.get(&id).copied()))),
                )
                .role("checkbox")
                .label(name)
                .a11y_selected(on)
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .key(format!("theme-screen-{id}"))
                .on_press(move |s: &mut Deck| {
                    if !s.theming.ticks.remove(&id) {
                        s.theming.ticks.insert(id);
                    }
                }),
        )
    }
    let count = ticked(s).len();
    let all = count == s.layouts.len();
    let changes = ticked(s)
        .iter()
        .any(|id| s.looks.get(id).copied() != s.theming.pick);
    let mut chooser = col().w(side).h(h).min_h(0.).gap(8.).child(
        text(t!("themes-use-on", theme = title(s.theming.pick)))
            .font(TextStyle::new(18., 600.))
            .color(ui(0.98)),
    );
    chooser = chooser
        .child(muted(t!("themes-help")).w_full().wrap())
        .child(
            list.mt(8.)
                .shrink()
                .min_h(0.)
                .scroll(rune::ScrollSpec::default())
                .on_scroll_offset_state(|s: &mut Deck, pos, _| s.theming.offset = pos.offset[1]),
        );
    if s.layouts.len() > 1 {
        chooser = chooser.child(
            row()
                .w_full()
                .h(44.)
                .px(12.)
                .gap(12.)
                .center_y()
                .radius(12.)
                .hover(controls::mark().alpha(0.05))
                .press(controls::mark().alpha(0.1))
                .child(tick(all))
                .child(body(t!("themes-all-screens")))
                .role("checkbox")
                .label(t!("themes-all-screens"))
                .a11y_selected(all)
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .key("theme-all")
                .on_press(|s: &mut Deck| {
                    if ticked(s).len() == s.layouts.len() {
                        s.theming.ticks.clear()
                    } else {
                        s.theming.ticks = s.names.iter().copied().collect()
                    }
                }),
        )
    }
    let action = match count {
        _ if !changes && count > 0 => t!("themes-in-use").to_owned(),
        0 => t!("themes-choose-screen").into(),
        n => t!("themes-apply", count = n),
    };
    chooser = chooser.child(
        controls::button(&action)
            .variant(rune_kit::ButtonVariant::Contrast)
            .control_size(rune_kit::ControlSize::Large)
            .disabled(!changes)
            .on_press(apply)
            .build(k)
            .w_full()
            .key("theme-apply"),
    );
    // It is for every theme, so it stands apart from the choice of screens.
    let line = || {
        let line = if left < 440. {
            col().items_start().gap(4.)
        } else {
            row().center_y().justify_between().gap(12.)
        };
        line.w_full().pl(4.)
    };
    let motion = line()
        .child(body(t!("themes-motion")))
        .child(controls::choice_action(
            k,
            "theme-motion",
            &[t!("themes-animated"), t!("themes-static")],
            s.chart_settings.still as usize,
            |s, i| {
                charts::motion::Settings {
                    still: i == 1,
                    ..s.chart_settings
                }
                .apply(s)
            },
        ));
    let motion = findable(motion, t!("themes-motion"), t!("themes-motion-words"));
    // Fewer pictures leave more of the computer to games.
    let rates = charts::motion::Settings::RATES;
    let names = ["15", "30", "60", t!("themes-rate-full")];
    let rate = line()
        .child(body(t!("themes-rate")))
        .child(controls::choice_action(
            k,
            "theme-rate",
            &names,
            rates
                .iter()
                .position(|rate| *rate == s.chart_settings.rate)
                .unwrap_or(rates.len() - 1),
            move |s, i| {
                charts::motion::Settings {
                    rate: rates[i],
                    ..s.chart_settings
                }
                .apply(s)
            },
        ));
    let rate = findable(rate, t!("themes-rate"), t!("themes-rate-words"));
    let chooser = findable(chooser, t!("themes-chooser"), t!("themes-chooser-words"));
    row()
        .size(w, h)
        .gap(32.)
        .child(
            col()
                .w(left)
                .h(h)
                .min_h(0.)
                .gap(12.)
                .child(motion)
                .child(rate)
                .child(
                    col()
                        .w(left)
                        .shrink()
                        .min_h(0.)
                        .scroll(rune::ScrollSpec::default())
                        .child(gallery)
                        .child(el().h(16.)),
                ),
        )
        .child(chooser.child(el().h(12.)))
}

fn tick(on: bool) -> El {
    let mark = el()
        .size(20., 20.)
        .center()
        .radius(6.)
        .border(1.5, if on { controls::mark() } else { ui(0.6) });
    if !on {
        return mark;
    }
    mark.fill(controls::mark()).child(
        canvas(Shape::new().stroke_with(
            vec![[3., 6.5], [5.5, 9.], [10., 3.5]],
            false,
            2.,
            LineCap::Round,
            controls::on_mark(),
        ))
        .size(13., 13.),
    )
}

// ---- Scenes

/// The first screen in the theme called `slug`, with the widgets that show it best.
pub fn dress(s: &mut Deck, slug: &str) {
    let theme = Theme::called(slug);
    s.layouts[0] = layout::sample_widgets(Some(theme));
    s.looks.insert(s.names[0], theme);
}

pub fn page_scene(s: &mut Deck) {
    s.looks.insert(s.names[0], Theme::called("neptune"));
    open(s);
    s.theming.pick = Some(Theme::called("aurora"))
}
