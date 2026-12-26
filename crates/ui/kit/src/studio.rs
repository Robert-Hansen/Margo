pub use margo_core::studio::accent;
pub use margo_core::studio::*;

use super::*;
use rune::{Family, LineCap, Shape, canvas};

/// What the ready-made accent colors are called.
pub fn accent_name(i: usize) -> &'static str {
    [
        t!("prefs-blue"),
        t!("prefs-lavender"),
        t!("prefs-pink"),
        t!("prefs-coral"),
        t!("prefs-amber"),
        t!("prefs-green"),
        t!("prefs-teal"),
        t!("prefs-violet"),
    ][i]
}

pub fn marker(s: &Deck) -> bool {
    match LOCAL.get().marker {
        1 => true,
        2 => false,
        _ => s.chart_settings.markers,
    }
}

pub fn widget(s: &Deck, look: Look, draw: impl FnOnce() -> El) -> El {
    let old = LOCAL.replace(look);
    let result = scoped(s, draw);
    LOCAL.set(old);
    result
}

pub fn enabled(s: &Deck) -> bool {
    s.options.cards == options::STUDIO
}

// Widget elements own the resulting TextStyle. Restore the controller's font
// as soon as the widget tree is built, including for library thumbnails.
pub fn scoped(s: &Deck, draw: impl FnOnce() -> El) -> El {
    let old = TYPE.replace((
        if let Some(f) = LOCAL.get().family {
            f
        } else if s.widget_font.is_empty() {
            themes::family().unwrap_or(Family::Sans)
        } else {
            Family::intern(&s.widget_font)
        },
        enabled(s) && themes::now().is_none(),
    ));
    let el = draw();
    TYPE.set(old);
    el
}

pub fn choose(s: &mut Deck, name: &str) {
    s.widget_font = resolve(name);
    persist(s);
    if s.active {
        sync(s);
    }
}

pub fn persist(s: &mut Deck) {
    if profiles::stored() && profiles::write(s.profile, FILE, s.widget_font.as_bytes()).is_err() {
        s.status = t!("style-font-not-saved").into()
    }
}

/// The colour of one widget: its text, or its accent, which is `accent` until somebody
/// chooses another.
pub fn color(s: &Deck, (p, i): (usize, usize), k: &Kit, name: &str, accent: Option<Color>) -> El {
    let look = s.layouts[p][i].look;
    let text_color = accent.is_none();
    let rgb = if text_color { look.text } else { look.accent };
    let base = accent.unwrap_or_else(|| ink(1.));
    let color = rgb.map_or(base, |v| rune_kit::Hsv::from_srgb8(v).to_color());
    let mut actions = row().center_y().gap(10.);
    if rgb.is_some() {
        actions = actions.child(controls::action(k, t!("common-reset"), move |s| {
            let look = &mut s.layouts[p][i].look;
            if text_color {
                look.text = None
            } else {
                look.accent = None
            }
            save(s);
        }));
    }
    let pick = controls::action(k, t!("style-choose-color"), move |s| {
        appearance::open_widget(s, p, i, text_color, color)
    })
    .key(if text_color {
        "style-text"
    } else {
        "style-accent"
    });
    setting(
        name,
        if rgb.is_some() {
            t!("common-custom")
        } else if accent.is_some_and(|c| c != tint(s)) {
            ""
        } else {
            t!("style-from-theme")
        },
        actions
            .child(
                el().size(20., 20.)
                    .radius(10.)
                    .fill(color)
                    .border(1., ui(0.6)),
            )
            .child(pick),
    )
}

pub fn font_menu(s: &Deck, k: &Kit, layer: &mut Vec<El>, target: Option<(usize, usize)>) -> El {
    let mut list = vec![rune_kit::ComboboxOption::new(
        "@default",
        if target.is_some() {
            t!("style-from-theme")
        } else {
            t!("style-system-default")
        },
    )];
    list.extend(
        rune_text::installed_families()
            .iter()
            .map(|f| rune_kit::ComboboxOption::new(f.name(), f.name())),
    );
    let name = target.map_or(s.widget_font.as_str(), |(p, i)| s.layouts[p][i].look.name());
    let current = if name.is_empty() { "@default" } else { name };
    controls::select("widget-font", &s.font_menu, &list, |s: &mut Deck| {
        &mut s.font_menu
    })
    .label(t!("style-widget-font"))
    .current(Some(current))
    .width(if target.is_some() {
        controls::SIDE
    } else {
        245.
    })
    .menu_width(350.)
    .search_label(t!("style-search-fonts"))
    .search_placeholder(t!("style-search-fonts"))
    .empty_message(t!("style-no-fonts"))
    .render_option(|option, _| {
        let family = if option.id == "@default" {
            Family::Sans
        } else {
            Family::intern(&option.id)
        };
        let preview = TextStyle::new(16., 400.).family(family);
        row()
            .center_y()
            .gap(10.)
            .child(
                text(option.label.clone())
                    .font(preview)
                    .w(205.)
                    .truncate_fade(),
            )
            .child(text("Aa  12:48").font(preview).max_w(80.).truncate_fade())
    })
    .on_choose(move |s, id, _| {
        if let Some((p, i)) = target {
            s.layouts[p][i].look.family = (id != "@default").then(|| Family::intern(id));
            save(s)
        } else {
            choose(s, id)
        }
    })
    .build_select(s, k, layer)
}

pub fn picker(s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El {
    let menu = font_menu(s, k, layer, None);
    let sample = scoped(s, || {
        label("Aa  12:48  75%", 16., ui(0.96))
            .max_w(154.)
            .truncate_fade()
    });
    let reset = controls::constrained(
        controls::button(t!("common-reset")).on_press(|s: &mut Deck| choose(s, "")),
        k,
        s.widget_font.is_empty(),
        t!("style-font-default"),
    );
    setting(
        t!("style-widget-font"),
        "",
        row()
            .center_y()
            .gap(10.)
            .child(sample)
            .child(menu)
            .child(reset),
    )
}

pub fn radius(s: &Deck, w: f32, h: f32) -> f32 {
    (w.min(h) * [0.135, 0.065, 0.20][s.options.corners as usize]).min(w.max(h) * 0.1)
}

pub fn card(s: &Deck, w: f32, h: f32, scale: f32, content: El) -> El {
    let hue = appearance::hue(s);
    let chroma = [0.008, 0.002, 0.065][s.options.tint as usize];
    el().size(w, h)
        .center()
        .radius(radius(s, w, h))
        .gradient(
            oklcha(0.224, chroma, hue, 0.965),
            oklcha(0.151, 0.004, hue, 0.98),
        )
        .border((1.55 * scale).max(0.65), oklcha(0.37, 0.008, hue, 0.8))
        .child(content)
}

pub fn badge(s: &Deck, title: &str, u: f32) -> El {
    el().h(33. * u)
        .px(12. * u)
        .center()
        .radius(17. * u)
        .gradient(tint(s).alpha(0.38), tint(s).alpha(0.19))
        .border(u.max(0.5), tint(s).alpha(0.46))
        .child(label(title, 18. * u, ink(0.94)))
}

pub fn line(s: &Deck, values: &[f32], w: f32, h: f32, u: f32, percent: bool) -> El {
    let mut panel = el().size(w, h);
    for f in [0.12, 0.5, 0.9] {
        panel = panel.child(
            el().absolute(0., h * f)
                .size(w, (u * 0.8).max(0.5))
                .fill(ink(1.).alpha(0.075)),
        )
    }
    if values.is_empty() {
        return panel;
    }
    let min = if percent {
        0.
    } else {
        values.iter().copied().fold(f32::INFINITY, f32::min)
    };
    let max = if percent {
        100.
    } else {
        values.iter().copied().fold(f32::NEG_INFINITY, f32::max)
    };
    let r = 5. * u;
    let points = path(values, w - 2. * r, h, min, max);
    let mut shape = Shape::new();
    if values.len() > 1 {
        let mut fill = points.clone();
        fill.extend([[w - 2. * r, h], [0., h]]);
        shape = shape
            .fill(fill, tint(s).alpha(0.075))
            .stroke_with(
                points.clone(),
                false,
                u * 7.,
                LineCap::Round,
                tint(s).alpha(0.11),
            )
            .stroke_with(
                points.clone(),
                false,
                u * 3.,
                LineCap::Round,
                charts::accent(s),
            );
    }
    panel = panel.child(canvas(shape).absolute(r, 0.).size(w - 2. * r, h));
    for (i, &[x, y]) in points.iter().enumerate() {
        if !s.chart_settings.markers && i + 1 == points.len() {
            continue;
        }
        let stride = values.len().div_ceil(6).max(1) * 10;
        if i + 1 == points.len()
            || (values.len() <= 8 && i % 10 == 0)
            || (values.len() > 8 && i % stride == 0 && i + stride / 2 < points.len())
        {
            panel = panel.child(
                el().absolute(x, y - r)
                    .size(2. * r, 2. * r)
                    .radius(r)
                    .fill(ink(0.17))
                    .border(1.7 * u, ink(0.95)),
            )
        }
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_font_is_scoped_to_widgets() {
        let mut s = init();
        let families = rune_text::installed_families();
        if let Some(family) = families.first() {
            choose(&mut s, family.name());
            assert_eq!(s.widget_font, family.name());
            scoped(&s, || {
                assert_eq!(TYPE.get().0, Family::intern(family.name()));
                el()
            });
            assert_eq!(TYPE.get().0, Family::Sans);
        }
        choose(&mut s, "@missing-font");
        assert_eq!(s.widget_font, "");
    }
}
