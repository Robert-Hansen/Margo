pub use margo_ui_kit::faces::names;

use super::*;
use rune::LineCap;

pub fn preview_row(
    key: &'static str,
    title: &str,
    w: f32,
    names: &[&str],
    active: usize,
    draw: impl Fn(usize, f32, f32) -> El,
    pick: impl Fn(&mut Deck, usize) + Copy + 'static,
) -> El {
    let count = names.len();
    let compact = count > 3;
    let (gap, height, art) = if compact {
        (6., 78., 40.)
    } else {
        (10., 106., 68.)
    };
    // At most four in a line.
    let line = if count > 4 { 4 } else { count };
    let width = (w - gap * (line - 1) as f32) / line as f32;
    let mut list = row().w(w).gap(gap).flex_wrap();
    for (id, &name) in names.iter().enumerate() {
        let selected = active == id;
        let preview = draw(id, width - if compact { 16. } else { 22. }, art);
        list = list.child(
            col()
                .size(width, height)
                .center()
                .gap(4.)
                .radius(12.)
                .fill(if selected { ink(0.27) } else { ink(0.18) })
                .border(
                    if selected { 2. } else { 1. },
                    if selected { ink(1.) } else { ink(0.33) },
                )
                .key(format!("{key}-{id}"))
                .child(el().size(width - 16., art + 2.).center().child(preview))
                .child(label(
                    name,
                    if count > 4 {
                        11.
                    } else if compact {
                        12.
                    } else {
                        13.5
                    },
                    ink(0.95),
                ))
                .role("button")
                .label(format!(
                    "{} · {name}{}",
                    title,
                    if selected { t!("style-selected") } else { "" }
                ))
                .cursor(rune::Cursor::Pointer)
                .focusable(true)
                .hover(ink(0.34))
                .press(ink(0.39))
                .feedback()
                .on_key(move |s: &mut Deck, ev, tx| {
                    let next = match ev.key {
                        rune::Key::Left | rune::Key::Up => id.saturating_sub(1),
                        rune::Key::Right | rune::Key::Down => (id + 1).min(count - 1),
                        rune::Key::Enter => {
                            pick(s, id);
                            return true;
                        }
                        _ => return false,
                    };
                    tx.focus(format!("{key}-{next}"), true);
                    true
                })
                .on_press(move |s: &mut Deck| pick(s, id)),
        );
    }
    list
}

pub fn ring(s: &Deck, d: f32, fraction: &themes::Glide, content: El) -> El {
    let parts = [ink(0.29), charts::accent(s)];
    let bold = d * [0.067, 0.038, 0.08, 0.096][studio::thickness()];
    let path = fraction.shape(d, d, move |v, mut path| {
        for (portion, color) in [1., v[0].clamp(0., 1.)].into_iter().zip(parts) {
            if portion <= 0. {
                continue;
            }
            let arc: Vec<[f32; 2]> = (0..=96)
                .map(|i| {
                    let a = std::f32::consts::TAU * portion * (i as f32 / 96.);
                    [d * (0.5 + 0.45 * a.sin()), d * (0.5 - 0.45 * a.cos())]
                })
                .collect();
            path = path.stroke_with(arc, false, bold, LineCap::Round, color);
        }
        path
    });
    el().size(d, d)
        .center()
        .child(path.absolute(0., 0.))
        .child(content)
}

pub fn segments(s: &Deck, w: f32, h: f32, fraction: &themes::Glide) -> El {
    let pitch = w / 20.;
    let width = pitch * 0.82;
    let mut line = row().gap(pitch * 0.18);
    for i in 0..20 {
        let full = move |v: f32| (v * 20. - i as f32).clamp(0., 1.);
        let mut cell = el().size(width, h).radius(width * 0.28).fill(ink(0.29));
        if fraction.going() || full(fraction.end()) > 0. {
            cell = cell.child(fraction.rect(
                el().radius(width * 0.28).fill(charts::accent(s)),
                move |v| [0., 0., width * full(v[0]), h],
            ))
        }
        line = line.child(cell)
    }
    line
}
