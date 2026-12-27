//! The Discord widget: who is in the call, who is talking, and buttons for the
//! microphone, the sound and favorite voice channels. The Discord app does the calling.
mod chat;
mod people;
mod scenes;

pub use chat::*;
pub use margo_ui_kit::voice::*;
pub use people::*;
pub use scenes::*;

use super::*;
use serde_json::json;

/// Shortest side of anything tappable, before scaling.
const TOUCH: f32 = 68.;

/// Whether something on the screens needs Discord.
pub fn wanted(s: &Deck) -> bool {
    s.layouts
        .iter()
        .flatten()
        .any(|r| r.kind == KIND || folder::uses_discord(s, r))
        || s.scenes.wants_calls()
}

/// How often the overlay should look for news, in milliseconds. Zero leaves it to the
/// normal update each second.
pub fn frame_delay(s: &Deck) -> u8 {
    let m = &s.voice;
    let shown = s
        .layouts
        .get(s.page)
        .is_some_and(|list| layout::seen(list).any(|r| r.kind == KIND));
    let busy = m
        .busy
        .is_some_and(|at| at.elapsed() < Duration::from_secs(4));
    let hush = m.options.hush && m.call.is_some();
    let active = m.open || busy || hush || !m.messages.is_empty();
    if m.engine.is_some() && (active || shown && m.call.is_some()) {
        100
    } else {
        0
    }
}

fn red() -> Color {
    oklcha(0.52, 0.19, 25., 1.)
}

fn green() -> Color {
    oklcha(0.72, 0.19, 148., 1.)
}

fn settings(m: &State, w: f32, u: f32) -> El {
    let line = |key: &'static str, title: &str, text: &str, on: bool, act: fn(&mut State)| {
        let track = el()
            .size(84. * u, 48. * u)
            .radius(24. * u)
            .fill(if on { blue() } else { ink(0.38) })
            .child(
                el().absolute(if on { 41. } else { 5. } * u, 5. * u)
                    .size(38. * u, 38. * u)
                    .radius(19. * u)
                    .fill(ink(1.)),
            );
        row()
            .key(key)
            .size(w - 14. * u, 104. * u)
            .center_y()
            .px(24. * u)
            .radius(16. * u)
            .fill(ink(0.2))
            .hover(ink(0.26))
            .press(ink(0.32))
            .child(
                col()
                    .gap(4. * u)
                    .child(label(title, 26. * u, ink(1.)))
                    .child(label(text, 20. * u, ink(0.8))),
            )
            .child(el().grow(1.))
            .child(track)
            .role("button")
            .label(format!(
                "{title}, {}",
                if on {
                    t!("common-on")
                } else {
                    t!("common-off")
                }
            ))
            .focusable(true)
            .clickable()
            .on_press(move |s: &mut Deck| act(&mut s.voice))
    };
    let mut page = col()
        .gap(10. * u)
        .child(
            row()
                .h(TOUCH * u)
                .center_y()
                .child(label(t!("common-settings"), 31. * u, ink(1.))),
        )
        .child(line(
            "voice-hush",
            t!("calls-quieter"),
            t!("calls-quieter-help"),
            m.options.hush,
            |m| m.set_options(|o| o.hush = !o.hush),
        ))
        .child(line(
            "voice-popups",
            t!("calls-messages"),
            if m.allowed {
                t!("calls-messages-help")
            } else {
                t!("calls-messages-ask")
            },
            m.options.messages,
            State::toggle_messages,
        ));
    if let Some((_, note)) = &m.note {
        page = page.child(label(note, 21. * u, ink(0.9)))
    }
    page
}

/// The full screen for choosing a channel and marking favorites.
pub fn screen(s: &Deck, w: f32, h: f32) -> El {
    let m = &s.voice;
    let u = (w / 1480.).min(h / 680.);
    let (inner, tall) = (w - 48. * u, h - 48. * u);
    let side = 400. * u;
    let wide = inner - side - 40. * u;
    let press = |node: El, act: Box<dyn Fn(&mut State)>| {
        node.hover(ink(0.34))
            .press(ink(0.4))
            .role("button")
            .focusable(true)
            .clickable()
            .on_press(move |s: &mut Deck| act(&mut s.voice))
    };
    let holder = |inside: El, name: &str| {
        el().size(TOUCH * u, TOUCH * u)
            .radius(16. * u)
            .center()
            .child(inside)
            .label(name.to_string())
    };
    let square =
        |glyph: &'static str, name: &str, color| holder(icons::symbol(glyph, 31. * u, color), name);
    let top = row()
        .size(side, TOUCH * u)
        .center_y()
        .gap(12. * u)
        .child(
            press(
                square("left", t!("common-back"), ink(1.)),
                Box::new(|m| m.open = false),
            )
            .key("voice-back"),
        )
        .child(label("Discord", 31. * u, ink(1.)));
    let mut servers = col()
        .w(side)
        .grow(1.)
        .min_h(0.)
        .gap(6. * u)
        .scroll(rune::ScrollSpec::default())
        .key("voice-servers");
    let all = std::iter::once((None, t!("calls-favorites")))
        .chain(m.servers.iter().map(|s| (Some(&s.id), s.name.as_str())));
    for (id, name) in all {
        let active = m.server.as_ref() == id && !m.setup;
        let target = id.cloned();
        let line = row()
            .size(side - 14. * u, TOUCH * u)
            .center_y()
            .gap(13. * u)
            .radius(13. * u)
            .fill(ink(if active { 0.3 } else { 0.18 }))
            .child(el().w(4. * u))
            .child(icons::symbol(
                if id.is_none() {
                    "heart-filled"
                } else {
                    "discord"
                },
                26. * u,
                ink(0.9),
            ))
            .child(
                label(name, 23. * u, ink(if active { 1. } else { 0.88 }))
                    .max_w(side - 90. * u)
                    .truncate_fade(),
            )
            .label(name.to_string());
        servers = servers.child(
            press(line, Box::new(move |m| m.browse(target.clone()))).key(match id {
                Some(id) => format!("voice-server-{id}"),
                None => "voice-favorites".into(),
            }),
        )
    }
    let mut left = col().size(side, tall).gap(12. * u).child(top);
    if m.status == Status::Ready {
        left = left.child(servers).child(
            press(
                row()
                    .size(side - 14. * u, TOUCH * u)
                    .center()
                    .gap(12. * u)
                    .radius(13. * u)
                    .fill(ink(if m.setup { 0.3 } else { 0.24 }))
                    .child(icons::symbol("setup", 26. * u, ink(0.92)))
                    .child(label(t!("common-settings"), 22. * u, ink(0.96)))
                    .label(t!("common-settings")),
                Box::new(|m| m.setup = true),
            )
            .key("voice-settings"),
        );
        left = left.child(
            press(
                row()
                    .size(side - 14. * u, TOUCH * u)
                    .center()
                    .radius(13. * u)
                    .fill(ink(0.24))
                    .child(label(t!("calls-disconnect"), 20. * u, ink(0.92)))
                    .label(t!("calls-disconnect")),
                Box::new(|m| {
                    m.open = false;
                    m.send(json!({"op":"forget"}))
                }),
            )
            .key("voice-forget"),
        )
    }
    let right = if let Some(page) = obstacle(m, wide, tall, u * 1.3) {
        page
    } else if m.setup {
        settings(m, wide, u)
    } else {
        let name = m
            .servers
            .iter()
            .find(|s| Some(&s.id) == m.server.as_ref())
            .map_or(t!("calls-favorites"), |s| &s.name);
        let empty = Vec::new();
        let (list, hint) = match (&m.server, &m.channels) {
            (None, _) if m.favorites.is_empty() => (&empty, t!("calls-favorites-empty")),
            (None, _) => (&m.favorites, ""),
            (_, None) => (&empty, ""),
            (_, Some(all)) if all.is_empty() => (all, t!("calls-no-channels")),
            (_, Some(all)) => (all, ""),
        };
        let mut page = col()
            .size(wide, tall)
            .gap(8. * u)
            .scroll(rune::ScrollSpec::default())
            .key(format!("voice-list-{}", m.server.as_deref().unwrap_or("")))
            .child(
                row()
                    .size(wide - 14. * u, TOUCH * u)
                    .center_y()
                    .child(label(name, 31. * u, ink(1.))),
            );
        if !hint.is_empty() {
            page = page.child(label(hint, 23. * u, ink(0.84)))
        }
        if m.server.is_some() && m.channels.is_none() {
            for i in 0..4 {
                page = page.child(flair::bone(wide - 14. * u, 76. * u, i as f32 * 0.5))
            }
        }
        for c in list {
            let here = m.call.as_ref().is_some_and(|call| call.id == c.id);
            let heart = m.is_favorite(&c.id);
            let (id, copy) = (c.id.clone(), c.clone());
            let room = wide - (14. + 92.) * u;
            let mut text = col().gap(2. * u).child(
                label(&c.name, 25. * u, ink(1.))
                    .max_w(room - 250. * u)
                    .truncate_fade(),
            );
            if m.server.is_none() && !c.server.is_empty() {
                text = text.child(label(&c.server, 18. * u, ink(0.76)))
            }
            let line = row()
                .size(room, 76. * u)
                .center_y()
                .gap(16. * u)
                .radius(15. * u)
                .fill(ink(0.2))
                .child(el().w(6. * u))
                .child(icons::symbol(
                    "speaker",
                    29. * u,
                    if here { green() } else { ink(0.9) },
                ))
                .child(text)
                .child(el().grow(1.))
                .child(label(
                    if here {
                        t!("calls-here")
                    } else {
                        t!("calendar-join")
                    },
                    21. * u,
                    if here { green() } else { ink(0.9) },
                ))
                .child(el().w(12. * u))
                .label(t!("calls-join", channel = c.name));
            let name = if heart {
                t!("calls-favorite-remove", channel = c.name)
            } else {
                t!("calls-favorite-add", channel = c.name)
            };
            let mark = flair::heart(
                &format!("voice-{}", c.id),
                heart,
                31. * u,
                ink(1.),
                accent(),
            );
            page = page.child(
                row()
                    .gap(14. * u)
                    .center_y()
                    .child(
                        press(line, Box::new(move |m| m.join(&id)))
                            .key(format!("voice-channel-{}", c.id)),
                    )
                    .child(
                        press(
                            holder(mark, &name).fill(ink(0.2)),
                            Box::new(move |m| m.toggle_favorite(&copy)),
                        )
                        .key(format!("voice-heart-{}", c.id)),
                    ),
            )
        }
        page
    };
    el().size(w, h).fill(ink(0.135)).center().child(
        row()
            .size(inner, tall)
            .gap(40. * u)
            .child(left)
            .child(right),
    )
}

fn widget(s: &mut Deck, w: i32, h: i32) {
    music::scene(s);
    s.layouts[0] = vec![layout::voice_sample(w, h)];
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn news_from_discord_updates_the_call() {
        let mut m = State::default();
        m.receive(&json!({"state":"ready"}));
        let person = |id: &str| json!({"id":id,"name":id,"avatar":null,"mute":false,"deaf":false});
        let call = |id: &str, all: Vec<Value>| json!({"call":{"id":id,"name":"a","server":null,"people":all}});
        m.receive(&call("1", vec![person("7"), person("8")]));
        m.receive(&json!({"speaking":"7","on":true}));
        m.receive(&json!({"speaking":"8","on":true}));
        m.receive(&json!({"speaking":"8","on":false}));
        assert!(m.speaking.contains("7") && m.speaking.len() == 1);
        // Someone who left is not talking any more.
        m.receive(&call("1", vec![person("8")]));
        assert!(m.speaking.is_empty());
        m.receive(&json!({"call":null}));
        assert!(m.call.is_none());
        // Channels of a server that is no longer shown are ignored.
        m.server = Some("5".into());
        m.receive(&json!({"server":"4","channels":[{"id":"1","name":"x"}]}));
        assert!(m.channels.is_none());
        m.receive(&json!({"server":"5","channels":[{"id":"1","name":"x"}]}));
        assert_eq!(m.channels.as_ref().unwrap().len(), 1);
        m.receive(&json!({"state":"closed"}));
        assert_eq!(m.status, Status::Closed);
        m.receive(&json!({"state":"stopped"}));
        assert_eq!(m.status.name(), "stopped");
        m.connect();
        assert_eq!(m.status, Status::Starting);
    }
}
