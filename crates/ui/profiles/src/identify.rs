pub use margo_ui_unpack::identify::*;

use super::*;

const TIME: Duration = Duration::from_secs(4);

fn badge(n: &usize, cx: &mut Cx<usize>) -> El {
    let (w, h) = cx.window_size();
    col()
        .size(w, h)
        .center()
        .radius(22.)
        .gradient(
            oklcha(0.31, 0.07, 271., 0.98),
            oklcha(0.17, 0.035, 268., 0.98),
        )
        .border(2., oklcha(0.74, 0.14, 272., 1.))
        .child(label(t!("common-display"), 20., ink(0.87)))
        .child(label(n.to_string(), h * 0.52, ink(1.)))
}

pub fn show(s: &mut Deck, tx: &mut Tx) {
    let Some(app) = &s.identify.app else { return };
    if s.identify.badges.is_empty() {
        for (i, d) in s.displays.iter().enumerate() {
            let display = match &d.id {
                Some(id) => DisplayTarget::Id(id.clone()),
                None if d.primary => DisplayTarget::Primary,
                None => {
                    s.status = t!("window-no-monitor-id").into();
                    continue;
                }
            };
            let n = platform::display_number(i, d.name.as_deref());
            let scale = d.scale.max(0.1) as f32;
            let (w, h) = (d.size.0 as f32 / scale, d.size.1 as f32 / scale);
            let height = (h * 0.19).clamp(144., 252.).min(h);
            let width = (height * 1.25).min(w);
            let placement = OverlayPlacement::Rect {
                x: (w - width) / 2.,
                y: (h - height) / 2.,
                width,
                height,
            };
            let handle = app.overlay(move || {
                (
                    OverlaySpec::new(PREFIX, (width, height), badge).options(OverlayOptions {
                        display,
                        placement: Some(placement),
                        input: OverlayInput::None,
                        level: OverlayLevel::AboveOverlays,
                        ..Default::default()
                    }),
                    n,
                )
            });
            handle.show();
            s.identify.badges.push(handle);
        }
        let delay = Duration::from_millis(100);
        s.identify.style_at = Some(Instant::now() + delay);
        tx.wake_after(delay)
    }
    s.identify.until = Some(Instant::now() + TIME);
    tx.wake_after(TIME);
}
