//! Sizes and panels for fingers. The music screens run on small touch displays, so
//! nothing tappable is smaller than [`TOUCH`], including lists after they open.
pub use margo_ui_kit::ytm::touch::*;

use super::*;

/// Shortest side of anything tappable, before scaling. About 9 mm on a 14.5 inch
/// 2560 × 720 display.
pub const TOUCH: f32 = 62.;

pub fn kit(u: f32) -> Kit {
    let mut k = controls::kit(false);
    k.metrics.field = Some(rune_kit::FieldMetrics {
        padding_x: 18. * u,
        radius: 12. * u,
        ..rune_kit::FieldMetrics::kit(&k)
    });
    k.metrics.dialog = Some(rune_kit::DialogMetrics {
        radius: 24. * u,
        padding: 26. * u,
        title: Some(studio::font(29. * u, 650.)),
        fill: Some(ink(0.2)),
        ..rune_kit::DialogMetrics::kit(&k)
    });
    k
}

/// A text field as tall as the buttons beside it.
pub fn field(
    name: &str,
    edit: &rune::TextEdit,
    u: f32,
    setup: impl FnOnce(rune_kit::TextInput) -> rune_kit::TextInput,
) -> El {
    let input = controls::field(name, edit)
        .placeholder(name)
        .height(TOUCH * u)
        .text_style(studio::font(22. * u, 500.));
    setup(input).build(&kit(u))
}

/// The button that opens a list and shows its current choice.
pub fn trigger(title: &str, current: El, w: f32, u: f32, picker: Picker) -> El {
    row()
        .size(w, TOUCH * u)
        .center_y()
        .radius(12. * u)
        .fill(ink(0.27))
        .hover(ink(0.34))
        .press(ink(0.39))
        .child(el().w(18. * u))
        .child(current)
        .child(el().grow(1.))
        .child(icons::symbol("disclosure", 24. * u, ink(0.85)))
        .child(el().w(18. * u))
        .role("button")
        .label(title.to_owned())
        .focusable(true)
        .clickable()
        .on_press(move |s: &mut Deck| s.ytm.picker = Some(picker))
}

/// The title and the choices of a list, with the current one marked.
fn choices(m: &State, picker: Picker) -> (String, Vec<(String, bool)>) {
    match picker {
        Picker::Channel => (
            t!("music-choose-a-channel").into(),
            m.channels
                .iter()
                .map(|c| {
                    let name = match &c.handle {
                        Some(handle) => format!("{} ({handle})", c.name),
                        None => c.name.clone(),
                    };
                    (name, c.active)
                })
                .collect(),
        ),
        Picker::Discord(i) => {
            let (title, items) = discord::setting(i);
            let current = discord::value(&m.prefs.discord.card, i);
            let items = items
                .iter()
                .map(|(id, name)| (language::text(name).to_string(), *id == current));
            (language::named(title), items.collect())
        }
        Picker::Preset => {
            let current = m.preset();
            let items = sound::PRESETS.iter().enumerate();
            let items = items.map(|(i, p)| (language::text(p.0).to_string(), current == Some(i)));
            (t!("music-choose-sound").into(), items.collect())
        }
        Picker::Song | Picker::AddTo | Picker::Sleep | Picker::EraseStats => {
            (String::new(), Vec::new())
        }
    }
}

fn choose(m: &mut State, picker: Picker, row: usize) {
    m.picker = None;
    match picker {
        Picker::Channel => {
            if let Some(c) = m.channels.get(row)
                && !c.active
                && !m.switching
            {
                let req = json!({"op":"switch_channel","page":c.page,"epoch":m.channel_epoch});
                m.switching = true;
                m.send(req);
            }
        }
        Picker::Discord(i) => {
            if let Some((id, _)) = discord::setting(i).1.get(row) {
                *discord::value_mut(&mut m.prefs.discord.card, i) = id.to_string();
                m.save()
            }
        }
        Picker::Preset => {
            m.prefs.eq = sound::PRESETS[row].1;
            m.save()
        }
        Picker::Song | Picker::AddTo | Picker::Sleep | Picker::EraseStats => {}
    }
}

/// Puts the open list or question above the music screens.
pub fn panels(s: &Deck, app: El, u: f32) -> El {
    let mut layers = Vec::new();
    if s.ytm.confirm {
        confirm(u, &mut layers)
    } else if s.ytm.picker == Some(Picker::EraseStats) {
        erase(u, &mut layers)
    } else if let Some(picker) = s
        .ytm
        .picker
        .filter(|p| !matches!(p, Picker::Song | Picker::AddTo | Picker::Sleep))
    {
        list(&s.ytm, picker, u, &mut layers)
    }
    if layers.is_empty() {
        app
    } else {
        rune_kit::root(app, layers)
    }
}

fn list(m: &State, picker: Picker, u: f32, layers: &mut Vec<El>) {
    let w = 700. * u;
    let inner = w - 52. * u;
    let (title, items) = choices(m, picker);
    let mut rows = col().w(inner).gap(8. * u);
    for (i, (name, current)) in items.into_iter().enumerate() {
        let mut option = row()
            .size(inner, 74. * u)
            .center_y()
            .radius(15. * u)
            .fill(if current { blue() } else { ink(0.28) })
            .hover(if current {
                blue().alpha(0.88)
            } else {
                ink(0.35)
            })
            .press(ink(0.42))
            .child(el().w(24. * u))
            .child(
                label(
                    &name,
                    25. * u,
                    if current {
                        themes::over(blue())
                    } else {
                        ink(1.)
                    },
                )
                .max_w(inner - 130. * u),
            )
            .child(el().grow(1.));
        if current {
            option = option
                .child(label(t!("common-current"), 20. * u, ink(1.)))
                .child(el().w(24. * u))
        }
        rows = rows.child(
            option
                .label(if current {
                    t!("common-is-current", name = name)
                } else {
                    name
                })
                .role("button")
                .focusable(true)
                .clickable()
                .key(format!("ytm-pick-{i}"))
                .on_press(move |s: &mut Deck| choose(&mut s.ytm, picker, i)),
        )
    }
    let close = |s: &mut Deck| s.ytm.picker = None;
    controls::dialog("ytm-picker", title, w)
        .body_scrollable(true)
        .on_close(close)
        .child(rows)
        .child(el().h(8. * u))
        .child(
            key(t!("common-cancel"), inner, TOUCH * u, false, |m| {
                m.picker = None
            })
            .hover(ink(0.33))
            .press(ink(0.42))
            .key("ytm-picker-cancel"),
        )
        .build(&kit(u), layers);
}

fn confirm(u: f32, layers: &mut Vec<El>) {
    let w = 700. * u;
    let half = (w - 66. * u) / 2.;
    controls::alert("ytm-confirm", t!("music-sign-out-question"), w)
        .on_close(|s: &mut Deck| s.ytm.confirm = false)
        .child(
            col()
                .gap(10. * u)
                .child(label(t!("music-sign-out-help"), 22. * u, ink(0.92)))
                .child(label(t!("music-sign-out-keeps"), 22. * u, ink(0.78))),
        )
        .child(el().h(28. * u))
        .child(
            row()
                .gap(14. * u)
                .child(
                    key(t!("common-cancel"), half, 70. * u, false, |m| {
                        m.confirm = false
                    })
                    .hover(ink(0.33))
                    .press(ink(0.42))
                    .key("ytm-cancel"),
                )
                .child(
                    key(t!("music-sign-out"), half, 70. * u, false, |m| {
                        if m.confirm && m.account {
                            m.confirm = false;
                            m.send(json!({"op":"logout"}))
                        }
                    })
                    .fill(oklcha(0.52, 0.19, 25., 1.))
                    .hover(oklcha(0.57, 0.19, 25., 1.))
                    .press(oklcha(0.45, 0.17, 25., 1.))
                    .key("ytm-confirm-button"),
                ),
        )
        .build(&kit(u), layers);
}

fn erase(u: f32, layers: &mut Vec<El>) {
    let w = 700. * u;
    let half = (w - 66. * u) / 2.;
    controls::alert("ytm-erase", t!("music-erase-question"), w)
        .on_close(|s: &mut Deck| s.ytm.picker = None)
        .child(label(t!("music-erase-help"), 22. * u, ink(0.92)))
        .child(el().h(28. * u))
        .child(
            row()
                .gap(14. * u)
                .child(
                    key(t!("common-cancel"), half, 70. * u, false, |m| {
                        m.picker = None
                    })
                    .hover(ink(0.33))
                    .press(ink(0.42))
                    .key("ytm-erase-cancel"),
                )
                .child(
                    key(t!("music-erase"), half, 70. * u, false, |m| {
                        m.picker = None;
                        m.stats.erase()
                    })
                    .fill(oklcha(0.52, 0.19, 25., 1.))
                    .hover(oklcha(0.57, 0.19, 25., 1.))
                    .press(oklcha(0.45, 0.17, 25., 1.))
                    .key("ytm-erase-button"),
                ),
        )
        .build(&kit(u), layers);
}
