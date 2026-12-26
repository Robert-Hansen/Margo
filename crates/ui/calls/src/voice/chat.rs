//! The messages of the channel.
use super::*;

/// New messages, over whatever is on the display.
pub fn messages(s: &Deck, w: f32, h: f32) -> Option<El> {
    let m = &s.voice;
    if m.messages.is_empty() {
        return None;
    }
    let u = layout::unit(w, h).max(0.5);
    let (cw, ch, pad) = (680. * u, 132. * u, 22. * u);
    let mut stack = col().absolute(w - cw - pad, pad).w(cw).gap(12. * u);
    for card in &m.messages {
        let serial = card.serial;
        let d = 84. * u;
        let face = el().size(d, d).clip_rounded(d / 2.);
        let face = match card.icon.as_ref().and_then(|i| m.avatars.get(i)) {
            Some(p) => face.pixels_fit(p, rune::SurfaceFit::Fill),
            None => face
                .fill(ink(0.3))
                .center()
                .child(icons::symbol("discord", 48. * u, ink(1.))),
        };
        let room = cw - d - 66. * u;
        let mut text = col().gap(4. * u).child(
            label(&card.title, 25. * u, ink(1.))
                .max_w(room)
                .truncate_fade(),
        );
        for line in work::wrapped(&card.body.replace('\n', " "), 44, 2) {
            text = text.child(label(line, 22. * u, ink(0.86)).max_w(room).truncate_fade())
        }
        stack = stack.child(
            row()
                .key(format!("voice-message-{serial}"))
                .size(cw, ch)
                .center_y()
                .gap(20. * u)
                .px(23. * u)
                .radius(28. * u)
                .fill(ink(0.17).alpha(0.98))
                .border(1.5 * u, ink(0.42))
                .child(face)
                .child(text)
                .role("button")
                .label(t!("calls-close-message", name = card.title))
                .transition(rune::Transition::opacity())
                .on_press(move |s: &mut Deck, tx: &mut Tx| {
                    s.voice.messages.retain(|m| m.serial != serial);
                    tx.animated()
                }),
        )
    }
    Some(stack)
}
