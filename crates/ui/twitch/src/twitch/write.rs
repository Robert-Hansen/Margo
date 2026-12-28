//! A page over the whole display, to write a message.
use super::parts::*;
use super::*;
use keyboard::{Key, Keyboard, plain};

pub fn press(s: &mut Deck, key: Key) {
    act(s, |hub| {
        let Some(m) = &mut hub.twitch.typing else {
            return;
        };
        match key {
            Key::Digits => m.digits ^= true,
            Key::Done if m.text.trim().is_empty() => {}
            // What was written stays until it can be sent.
            Key::Done if hub.twitch.state != "ready" => hub.twitch.say(t!("player-twitch-offline")),
            Key::Done => {
                let reply = m.reply.as_ref().map(|r| r.0.clone());
                let say = json!({
                    "op":"say", "channel":m.channel, "text":m.text.trim(), "reply":reply,
                });
                hub.twitch.typing = None;
                hub.to_twitch(say)
            }
            Key::Letter(_) if m.text.chars().count() >= LETTERS => {}
            _ => key.write(&mut m.text),
        }
    })
}

/// None while nothing is written.
pub fn screen(s: &Deck, w: f32, h: f32) -> Option<El> {
    let hub = s.links.lock().unwrap();
    let m = hub.twitch.typing.as_ref()?;
    let u = layout::unit(w, h).max(0.4);
    let (pad, top) = (28. * u, 84. * u);
    let room = w - 2. * pad;
    let to = match &m.reply {
        Some((_, name)) => t!("twitch-answer-to", name = name.as_str()),
        None if hub.twitch.is_mine(&m.channel) => t!("twitch-my-chat").into(),
        None => {
            let channel = hub.twitch.channel(&m.channel);
            channel.map_or(m.channel.clone(), |c| c.name.clone())
        }
    };
    let close = plain(t!("common-close"), 190. * u, top, false, |s| {
        act(s, |hub| hub.twitch.typing = None)
    })
    .key("twitch-write-close");
    let head = row()
        .size(room, top)
        .center_y()
        .gap(16. * u)
        .child(
            el().grow(1.)
                .min_w(0.)
                .child(fitted(&to, 36. * u, room - 220. * u, ink(1.))),
        )
        .child(close);
    // What was written last stays in view.
    let size = 38. * u;
    let inner = room - 48. * u;
    let mut lines = flow(&m.text, size, 0., inner);
    let old = lines.len().saturating_sub(2);
    lines.drain(..old);
    let mut text = col().gap(4. * u);
    if m.text.is_empty() {
        text = text.child(label(t!("twitch-write"), size, dim()))
    } else {
        text = text.children(lines.iter().map(|l| label(l, size, ink(1.))))
    }
    let field = col()
        .size(room, 128. * u)
        .justify_center()
        .px(24. * u)
        .radius(24. * u)
        .fill(ink(0.235))
        .label(m.text.clone())
        .child(text);
    let keys = Keyboard::new(t!("twitch-send"), !m.text.trim().is_empty(), press);
    let keys = keys.digits(m.digits);
    let left = h - 2. * pad - top - 128. * u - 32. * u;
    let page = col()
        .size(w, h)
        .px(pad)
        .py(pad)
        .gap(16. * u)
        .fill(pen::solid(ink(0.17)))
        .child(head)
        .child(field)
        .child(keys.low(room, left, u));
    Some(page.key("twitch-writing"))
}
