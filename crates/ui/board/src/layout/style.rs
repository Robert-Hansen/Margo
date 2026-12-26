//! The style of one widget: the usual choices first, and the rest behind a fold.
use super::*;

/// Settings and style, one beside the other.
pub fn tabs(s: &Deck) -> El {
    let tab = |name: &str, key: &str, style: bool| {
        let on = s.edit.styling == style;
        col()
            .key(key.to_owned())
            .role("tab")
            .label(name.to_owned())
            .a11y_selected(on)
            .focusable(true)
            .clickable()
            .child(row().h(38.).px(2.).center_y().child(label(
                name,
                13.5,
                ui(if on { 0.97 } else { 0.76 }),
            )))
            .child(
                el().w_full()
                    .h(2.)
                    .fill(if on { brand() } else { brand().alpha(0.) }),
            )
            .on_press(move |s: &mut Deck| {
                s.edit.styling = style;
                for menu in &mut s.edit.gauge_menus {
                    menu.close();
                }
                s.font_menu.close()
            })
    };
    col()
        .w_full()
        .child(
            row()
                .gap(20.)
                .child(tab(t!("common-settings"), "widget-settings", false))
                .child(tab(t!("editor-style"), "widget-style", true)),
        )
        .child(el().w_full().h(1.).fill(ui(0.34)))
}

/// The accent colour of a widget: a few to press, any other, and the one of the theme.
fn accent(s: &Deck, i: usize, k: &Kit) -> El {
    let p = s.page;
    let r = s.layouts[p][i];
    let mut dots = row().w_full().justify_between();
    for n in 0..8 {
        let rgb = rune_kit::Hsv::from_color(studio::accent(n)).to_srgb8();
        let on = r.look.accent == Some(rgb);
        dots = dots.child(
            el().size(30., 30.)
                .center()
                .radius(15.)
                .border(2., controls::mark().alpha(if on { 1. } else { 0. }))
                .key(format!("style-accent-{n}"))
                .role("radio")
                .label(t!("prefs-accent-name", name = studio::accent_name(n)))
                .a11y_selected(on)
                .focusable(true)
                .clickable()
                .child(el().size(22., 22.).radius(11.).fill(studio::accent(n)))
                .on_press(move |s: &mut Deck| {
                    s.layouts[p][i].look.accent = Some(rgb);
                    save(s)
                }),
        )
    }
    let water = r.kind == kinds::WATER;
    let now = if water {
        drinks::color(s, r.mode)
    } else {
        tint(s)
    };
    let now = r
        .look
        .accent
        .map_or(now, |v| rune_kit::Hsv::from_srgb8(v).to_color());
    let from = if r.look.accent.is_some() {
        controls::action(k, t!("style-from-theme"), move |s| {
            s.layouts[p][i].look.accent = None;
            save(s)
        })
        .key("style-accent-theme")
    } else if water {
        el()
    } else {
        muted(t!("style-from-theme"))
    };
    let other = controls::action(k, t!("style-other-color"), move |s| {
        appearance::open_widget(s, p, i, false, now)
    });
    col().w_full().gap(10.).child(dots).child(
        row()
            .w_full()
            .center_y()
            .justify_between()
            .child(from)
            .child(other.key("style-accent")),
    )
}

/// Number, unit and name of a sensor, each with a size and a weight.
fn parts(s: &Deck, i: usize, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let p = s.page;
    let r = s.layouts[p][i];
    let sizes = studio::SIZES.map(|n| format!("{n}%"));
    let names = [
        t!("style-number"),
        t!("style-unit"),
        t!("style-sensor-name"),
    ];
    let mut rows = Vec::new();
    for (part, title) in names.into_iter().enumerate() {
        let style = r.look.gauge[part];
        let mut fields = row().center_y().gap(10.);
        for weight in [false, true] {
            let index = part * 2 + usize::from(weight);
            let items = if weight {
                studio::WEIGHTS.to_vec()
            } else {
                sizes.iter().map(String::as_str).collect()
            };
            let options = items
                .iter()
                .map(|&v| {
                    let weight = studio::WEIGHTS.iter().find(|w| **w == v);
                    rune_kit::ComboboxOption::new(v, weight.map_or(v, |w| language::text(w)))
                })
                .collect::<Vec<_>>();
            let current = if weight {
                studio::WEIGHTS[style.weight as usize]
            } else {
                sizes[(style.size as usize - 60) / 10].as_str()
            };
            let menu = controls::select(
                format!("gauge-text-{index}"),
                &s.edit.gauge_menus[index],
                &options,
                move |s: &mut Deck| &mut s.edit.gauge_menus[index],
            )
            .label(if weight {
                t!("style-weight-of", name = title)
            } else {
                t!("style-size-of", name = title)
            })
            .current(Some(current))
            .width(if weight { 182. } else { 96. })
            .menu_width(158.)
            .on_choose(move |s, id, _| {
                let target = &mut s.layouts[p][i].look.gauge[part];
                if weight {
                    if let Some(n) = studio::WEIGHTS.iter().position(|&v| v == id) {
                        target.weight = n as u8
                    }
                } else if let Some(n) = id
                    .trim_end_matches('%')
                    .parse::<u8>()
                    .ok()
                    .filter(|n| studio::SIZES.contains(n))
                {
                    target.size = n
                }
                save(s)
            })
            .build_select(s, k, layer);
            fields = fields.child(menu);
        }
        rows.push(setting(title, "", fields));
    }
    rows
}

fn fold(s: &Deck) -> El {
    let open = s.edit.parts;
    let turn = if open { std::f32::consts::PI } else { 0. };
    row()
        .w_full()
        .min_h(54.)
        .center_y()
        .gap(10.)
        .key("style-parts")
        .role("button")
        .label(t!("style-parts"))
        .expanded(open)
        .focusable(true)
        .clickable()
        .child(
            label(t!("style-parts"), 13.5, ui(0.95))
                .grow(1.)
                .min_w(0.)
                .wrap(),
        )
        .child(
            el().size(15., 15.)
                .center()
                .rotate(turn)
                .child(icons::symbol("disclosure", 15., ui(0.76))),
        )
        .on_press(move |s: &mut Deck| s.edit.parts = !open)
}

/// Everything about how the selected widget looks.
pub fn style(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    /// Small, normal and large, in percent.
    const TEXT: [u8; 3] = [80, 100, 120];
    /// The lines from thin to heavy, as they are saved. The first is the usual one.
    const LINES: [u8; 4] = [1, 0, 2, 3];
    let (p, i) = (s.page, s.edit.selected);
    let r = s.layouts[p][i];
    let sensors = kinds::is_sensors(r.kind);
    let mut rows = Vec::new();
    if sensors {
        let now = TEXT
            .iter()
            .position(|n| r.look.gauge.iter().all(|t| t.size == *n));
        let names = [t!("common-small"), t!("common-normal"), t!("common-large")];
        let size = controls::segments(&names, now)
            .width(Some(w))
            .on_pick(move |s: &mut Deck, n: usize, _: &mut Tx| {
                for part in &mut s.layouts[p][i].look.gauge {
                    part.size = TEXT[n]
                }
                save(s)
            })
            .build(k)
            .clickable()
            .key("gauge-size");
        rows.push(setting(t!("style-text-size"), "", size))
    }
    rows.push(setting(
        t!("style-font"),
        "",
        studio::font_menu(s, k, layer, Some((p, i))),
    ));
    rows.push(setting(t!("style-accent-color"), "", accent(s, i, k)));
    rows.push(studio::color(s, (p, i), k, t!("style-text-color"), None));
    if sensors
        || (r.face == 1 && matches!(r.kind, kinds::PROGRESS | kinds::DRIVES | kinds::BATTERY))
    {
        let now = LINES.iter().position(|n| *n == r.look.thickness);
        rows.push(setting(
            t!("style-thickness"),
            "",
            controls::choice(
                k,
                "gauge-width",
                &[
                    t!("style-thin"),
                    t!("common-normal"),
                    t!("style-weight-bold"),
                    t!("style-heavy"),
                ],
                now.unwrap_or(1),
                move |s, n| s.layouts[p][i].look.thickness = LINES[n],
            ),
        ));
    }
    // A theme brings its own background, and some widgets are never on a card.
    let bare = kinds::is_clock(r.kind) || folder::holds(r.kind) || r.kind == timers::KIND;
    if s.options.cards == options::AS_SET && !bare && themes::of(s, p).is_none() {
        rows.push(surface(s, k))
    }
    if sensors {
        rows.push(fold(s));
        if s.edit.parts {
            rows.extend(parts(s, i, k, layer));
            rows.push(setting(
                t!("style-end-marker"),
                "",
                controls::choice(
                    k,
                    "gauge-marker",
                    &[t!("common-default"), t!("common-show"), t!("style-hide")],
                    r.look.marker as usize,
                    move |s, n| s.layouts[p][i].look.marker = n as u8,
                ),
            ));
        }
    }
    let back = (r.look != studio::Look::default()).then(|| {
        controls::button(t!("editor-theme-style"))
            .control_size(rune_kit::ControlSize::Large)
            .on_press(move |s: &mut Deck| {
                s.layouts[p][i].look = Default::default();
                save(s)
            })
            .build(k)
            .clickable()
            .w_full()
            .mt(12.)
            .key("style-reset")
    });
    col().w(w).child(group(w, rows)).children(back).key("style")
}
