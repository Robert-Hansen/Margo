pub use margo_ui_feeds::appearance::start;
pub use margo_ui_feeds::appearance::*;

use super::*;
use rune_kit::{ColorPicker, Kit};

pub fn open(s: &mut Deck) {
    s.custom.threshold = false;
    s.custom.widget = None;
    start(s, tint(s))
}

pub fn choose(s: &mut Deck, rgb: Option<[u8; 3]>) {
    if s.access.viewer {
        return;
    }
    s.custom = Accent {
        rgb,
        ..Default::default()
    };
    save(s);
    if !s.custom.persist(s.profile) {
        s.status = t!("style-accent-not-saved").into()
    }
}

fn close(s: &mut Deck) {
    s.custom.open = false
}

pub fn dialog(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    if !s.custom.open {
        return;
    }
    let Some((hsv, inputs)) = s.custom.draft.zip(s.custom.inputs.as_ref()) else {
        return;
    };
    let title = if s.custom.threshold {
        t!("style-threshold-color")
    } else if s.custom.widget.is_some_and(|(_, _, text)| text) {
        t!("style-text-color")
    } else {
        t!("style-accent-color")
    };
    let picker = ColorPicker::new(hsv)
        .label(title)
        .size(306., 160.)
        .on_change(|s: &mut Deck, hsv, _| s.custom.draft = Some(hsv))
        .inputs(inputs, |s: &mut Deck| s.custom.inputs.as_mut().unwrap())
        .build(k);
    controls::dialog("accent-picker", title, 356.)
        .on_close(close)
        .child(picker)
        .child(
            controls::footer()
                .child(
                    el().size(24., 24.)
                        .radius(12.)
                        .fill(hsv.to_color())
                        .border(1., ui(0.55)),
                )
                .child(controls::action(k, t!("common-cancel"), close))
                .child(
                    controls::action(k, t!("common-apply"), |s| {
                        if let Some(hsv) = s.custom.draft {
                            if s.custom.threshold {
                                s.edit.thresholds.rgb = hsv.to_srgb8();
                                close(s)
                            } else if let Some((p, i, text)) = s.custom.widget.take() {
                                close(s);
                                if !s.access.viewer
                                    && let Some(r) =
                                        s.layouts.get_mut(p).and_then(|list| list.get_mut(i))
                                {
                                    let rgb = Some(hsv.to_srgb8());
                                    if text {
                                        r.look.text = rgb
                                    } else {
                                        r.look.accent = rgb
                                    }
                                    save(s)
                                }
                            } else {
                                choose(s, Some(hsv.to_srgb8()))
                            }
                        }
                    })
                    .key("accent-apply"),
                ),
        )
        .build(k, layer);
}

pub fn resize_frame(mut frame: El, maximized: bool) -> El {
    use rune::ResizeEdge::{East, North, NorthEast, NorthWest, South, SouthEast, SouthWest, West};

    if maximized {
        return frame;
    }
    let corner = Some(12.);
    let edge = Some(0.);
    for (side, l, t, r, b) in [
        (North, corner, edge, corner, None),
        (South, corner, None, corner, edge),
        (East, None, corner, edge, corner),
        (West, edge, corner, None, corner),
        (NorthWest, edge, edge, None, None),
        (NorthEast, None, edge, edge, None),
        (SouthWest, edge, None, None, edge),
        (SouthEast, None, None, edge, edge),
    ] {
        let hit = el().pin(l, t, r, b);
        let hit = match side {
            North | South => hit.h(6.),
            East | West => hit.w(6.),
            _ => hit.size(12., 12.),
        };
        frame = frame.child(hit.window_resize(side));
    }
    frame
}
