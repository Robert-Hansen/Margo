pub use margo_core::updates::*;

use super::*;
use rune::Live;

/// The last choice. Rolling digits come first, as every widget starts with them.
const INSTANT: u8 = 3;
/// How long a number fades or slides in.
const CHANGE: Duration = Duration::from_millis(240);

pub fn value(s: &Deck, id: u64, slot: usize, v: String, size: f32, c: Color) -> El {
    let c = studio::foreground(c);
    value_in(s, id, slot, v, studio::font(size, 600.), c)
}

/// The same in a font of its own.
pub fn value_in(s: &Deck, id: u64, slot: usize, v: String, font: rune::TextStyle, c: Color) -> El {
    let mode = if id == 0 {
        INSTANT
    } else {
        s.layouts
            .iter()
            .flatten()
            .find(|r| r.id == id)
            .map_or(INSTANT, |r| r.animation)
    };
    if mode == 0 {
        return flair::roll(&format!("value-{id}-{slot}"), v, font, c, false);
    }
    let size = font.size;
    let base = text(v.clone()).font(font).color(c);
    if mode == INSTANT {
        return base;
    }
    let mut frames = s.updates.0.lock().unwrap();
    let (old, start) = frames
        .values
        .entry((id, slot))
        .or_insert_with(|| (v.clone(), None));
    if *old != v {
        *old = v;
        *start = Some(Instant::now())
    }
    let Some(start) = *start else { return base };
    // The preview shows each number at once while the display is on.
    let quiet = s.active && s.controller.is_none() || s.strip.still();
    if quiet || start.elapsed() >= CHANGE {
        return base;
    }
    let (clear, place) = (Live::new(1.), Live::new([0.; 2]));
    let face = base.live_opacity(&clear).live_offset(&place);
    let turn = move || {
        let way = start.elapsed().as_secs_f32() / CHANGE.as_secs_f32();
        let left = (1. - way.min(1.)).powi(2);
        clear.set(1. - left * 0.68);
        if mode == 2 {
            place.set([0., size * 0.18 * left]);
        }
        way < 1.
    };
    turn();
    el().child(face)
        .child(themes::motion::brief(move |_, shape| (shape, turn())))
}

pub fn setting_row(s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El {
    let p = s.page;
    let i = s.edit.selected;
    let names = [
        t!("style-rolling"),
        t!("style-fade"),
        t!("style-slide"),
        t!("style-instant"),
    ];
    let opts = names
        .iter()
        .map(|t| rune_kit::ComboboxOption::new(*t, *t))
        .collect::<Vec<_>>();
    let menu = controls::select("value-motion", &s.motion_menu, &opts, |s: &mut Deck| {
        &mut s.motion_menu
    })
    .label(t!("style-value-animation"))
    .current(Some(names[s.layouts[p][i].animation as usize]))
    .on_choose(move |s, id, _| {
        if let Some(n) = names.iter().position(|t| *t == id) {
            devices::ensure(s);
            s.layouts[p][i].animation = n as u8;
            save(s)
        }
    })
    .build_select(s, k, layer);
    setting(t!("style-value-animation"), "", menu)
}
