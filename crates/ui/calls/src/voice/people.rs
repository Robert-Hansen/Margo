//! Who is in the call.
use super::*;

pub(super) fn button(
    glyph: &'static str,
    name: &str,
    w: f32,
    u: f32,
    fill: Color,
    act: impl Fn(&mut State) + 'static,
) -> El {
    // Beside the symbol only where the name has room.
    let wide = rune_text::measure(name, &[], studio::font(20. * u, 600.), None).0;
    let narrow = !glyph.is_empty() && (w <= 124. * u || wide > w - 57. * u);
    let mut face = if narrow {
        col().gap(3. * u)
    } else {
        row().gap(9. * u)
    }
    .size(w, TOUCH * u)
    .center()
    .radius(16. * u)
    .fill(fill)
    .label(name.to_string());
    if !glyph.is_empty() {
        face = face.child(icons::symbol(glyph, 28. * u, themes::over(fill)))
    }
    let (size, taken) = match (narrow, glyph.is_empty()) {
        (true, _) => (16., 8.),
        (_, true) => (20., 20.),
        _ => (20., 57.),
    };
    face = face.child(fitted(name, size * u, w - taken * u, themes::over(fill)));
    gesture(face, u, move |s| act(&mut s.voice))
}

pub fn portrait(m: &State, p: &Person, d: f32) -> El {
    let hue = p.id.bytes().map(u32::from).sum::<u32>() * 47 % 360;
    let base = el().size(d, d).clip_rounded(d / 2.);
    if let Some(img) = p.avatar.as_ref().and_then(|a| m.avatars.get(a)) {
        base.pixels_fit(img, rune::SurfaceFit::Fill)
    } else {
        let letter: String = p
            .name
            .chars()
            .take(1)
            .flat_map(char::to_uppercase)
            .collect();
        base.fill(oklcha(0.5, 0.12, hue as f32, 1.))
            .center()
            .child(label(letter, d * 0.42, ink(1.)))
    }
}

pub fn person(m: &State, p: &Person, w: f32, u: f32) -> El {
    let d = 54. * u;
    let ring = 4. * u;
    let talking = m.speaking.contains(&p.id) && !p.mute;
    let full = d + 2. * ring;
    let mut face = el()
        .size(full, full)
        .radius(full / 2.)
        .fill(if talking { green() } else { ink(1.).alpha(0.) })
        .child(portrait(m, p, d).absolute(ring, ring));
    if p.quiet && !p.mute {
        let b = 25. * u;
        face = face.child(
            el().absolute(full - b, full - b)
                .size(b, b)
                .radius(b / 2.)
                .fill(ink(0.4))
                .center()
                .child(icons::symbol("silent", 16. * u, ink(1.))),
        )
    }
    if p.mute {
        let b = 25. * u;
        face = face.child(
            el().absolute(full - b, full - b)
                .size(b, b)
                .radius(b / 2.)
                .fill(red())
                .center()
                .child(icons::symbol(
                    if p.deaf { "deaf" } else { "mic-off" },
                    16. * u,
                    ink(1.),
                )),
        )
    }
    let state = match (p.deaf, p.mute, talking) {
        (true, ..) => t!("calls-is-deafened"),
        (_, true, _) => t!("calls-is-muted"),
        (.., true) => t!("calls-is-talking"),
        _ => "",
    };
    col()
        .size(w, 88. * u)
        .center()
        .gap(3. * u)
        .label(format!("{}{state}", p.name))
        .child(face)
        .child(
            label(&p.name, 16. * u, ink(if talking { 1. } else { 0.86 }))
                .max_w(w - 6. * u)
                .truncate_fade(),
        )
}

/// What stands between the user and their calls, and the button that helps.
pub fn obstacle(m: &State, w: f32, h: f32, u: f32) -> Option<El> {
    let (title, text) = match m.status {
        Status::Ready => return None,
        Status::Starting => ("Discord", t!("common-connecting")),
        Status::Closed => (t!("calls-discord-closed"), t!("calls-open-discord")),
        Status::Stopped => (t!("calls-discord-closed"), t!("calls-open-again")),
        Status::Connect => ("Discord", t!("calls-connect-help")),
        Status::Asking => (t!("calls-look"), t!("calls-authorize-here")),
        Status::Broken => ("Discord", t!("calls-part-missing")),
    };
    let text = m.note.as_ref().map_or(text, |n| &n.1);
    let mut page = col()
        .size(w, h)
        .center()
        .gap(9. * u)
        .child(icons::symbol("discord", 46. * u, ink(0.92)))
        .child(label(title, 25. * u, ink(1.)))
        .child(fitted(text, 18. * u, w - 20. * u, ink(0.8)));
    let action = match m.status {
        Status::Connect => t!("common-connect"),
        Status::Stopped | Status::Broken => t!("common-try-again"),
        _ => "",
    };
    if !action.is_empty() {
        page = page.child(
            button(
                "",
                action,
                190. * u,
                u,
                blue(),
                margo_ui_kit::voice::State::connect,
            )
            .key("voice-connect"),
        )
    }
    Some(page)
}

/// A list in its place. A finger scrolls to what does not fit.
pub fn scrolled(key: &str, list: El, [w, h]: [f32; 2], whole: f32) -> El {
    let place = col().key(key.to_owned()).size(w, h.max(0.));
    if whole <= h + 1. {
        return place.child(list);
    }
    let place = place.scroll(rune::ScrollSpec::default());
    place.scroll_edge_fade(24.).child(list)
}

pub fn tile(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    if !preview && let Some(rest) = connections::rest(s, KIND) {
        let words = ["discord", "Discord", t!("calls-connect-help")];
        return connections::asleep(s, rest, words, KIND, w, h);
    }
    let sample;
    let m = if preview && s.voice.status != Status::Ready {
        sample = State::sample();
        &sample
    } else {
        &s.voice
    };
    let u = (w / 320.).min(h / 240.);
    let inner = w - 28. * u;
    let tall = h - 18. * u;
    if let Some(page) = obstacle(m, w, h, u) {
        return page;
    }
    let gap = 8. * u;
    let head = |glyph, title: &str, sub: &str, color| {
        let room = inner - 50. * u;
        let mut text = col().child(label(title, 22. * u, ink(1.)).max_w(room).truncate_fade());
        if !sub.is_empty() {
            text = text.child(label(sub, 16. * u, ink(0.78)).max_w(room).truncate_fade())
        }
        gesture(
            row()
                .size(inner, 46. * u)
                .center_y()
                .gap(11. * u)
                .radius(12. * u)
                .child(icons::symbol(glyph, 29. * u, color))
                .child(text)
                .label(t!("calls-choose-channel")),
            u,
            |s| s.voice.show(),
        )
        .key("voice-channels")
    };
    let note = m.note.as_ref().map(|n| n.1.as_str());
    let body = col().size(inner, tall).gap(gap);
    let Some(call) = &m.call else {
        let head = head(
            "discord",
            t!("calls-none"),
            note.unwrap_or(t!("calls-tap-to-choose")),
            ink(0.92),
        );
        let space = tall - 46. * u - gap;
        let across = ((inner + gap) / (230. * u)).floor().clamp(1., 4.) as usize;
        let wide = (inner - gap * (across - 1) as f32) / across as f32;
        let rows = m.favorites.len().max(1).div_ceil(across);
        let whole = rows as f32 * (TOUCH * u + gap) - gap;
        let mut list = col().size(inner, whole).gap(gap);
        if m.favorites.is_empty() {
            list = list.child(button(
                "heart",
                t!("calls-pick-favorites"),
                inner,
                u,
                blue(),
                State::show,
            ))
        }
        for line in m.favorites.chunks(across) {
            let mut r = row().gap(gap);
            for c in line {
                let id = c.id.clone();
                r = r.child(
                    button("speaker", &c.name, wide, u, ink(0.32), move |m| m.join(&id))
                        .key(format!("voice-join-{}", c.id)),
                )
            }
            list = list.child(r)
        }
        return col()
            .size(w, h)
            .center()
            .child(body.child(head).child(scrolled(
                "voice-favorites",
                list,
                [inner, space],
                whole,
            )));
    };
    if let Some(p) = m.chosen() {
        return col()
            .size(w, h)
            .center()
            .child(volume(m, p, inner, u).h(tall).center());
    }
    let title = call.name.as_deref().filter(|n| !n.is_empty());
    let head = head(
        "speaker",
        title.unwrap_or(t!("calls-call")),
        note.or(call.server.as_deref()).unwrap_or_default(),
        green(),
    );
    let space = tall - (46. + TOUCH) * u - 2. * gap;
    let across = (inner / (80. * u)).floor().max(1.) as usize;
    let cell = inner / across as f32;
    let whole = call.people.len().div_ceil(across) as f32 * 88. * u;
    let cells = call.people.iter().enumerate().map(|(i, p)| {
        let face = person(m, p, cell, u);
        if Some(&p.id) == m.me.as_ref() {
            return face;
        }
        let id = p.id.clone();
        gesture(face.radius(14. * u), u, move |s| {
            s.voice.person = Some(id.clone())
        })
        .key(format!("voice-person-{i}"))
    });
    let mut people = col().size(inner, whole.max(space)).center();
    let mut cells = cells.peekable();
    while cells.peek().is_some() {
        let mut r = row();
        for cell in cells.by_ref().take(across) {
            r = r.child(cell)
        }
        people = people.child(r)
    }
    let people = scrolled("voice-people", people, [inner, space], whole);
    let third = (inner - 2. * gap) / 3.;
    let muted = m.mute || m.deaf;
    let state = |on| if on { red() } else { ink(0.32) };
    let buttons = row()
        .gap(gap)
        .child(
            button(
                if muted { "mic-off" } else { "mic" },
                if muted {
                    t!("calls-unmute")
                } else {
                    t!("calls-mute")
                },
                third,
                u,
                state(muted),
                State::toggle_mute,
            )
            .key("voice-mute"),
        )
        .child(
            button(
                if m.deaf { "deaf" } else { "headphones" },
                if m.deaf {
                    t!("calls-undeafen")
                } else {
                    t!("calls-deafen")
                },
                third,
                u,
                state(m.deaf),
                State::toggle_deaf,
            )
            .key("voice-deafen"),
        )
        .child(
            button("close", t!("calls-leave"), third, u, ink(0.32), |m| {
                m.send(json!({"op":"leave"}))
            })
            .key("voice-leave"),
        );
    col()
        .size(w, h)
        .center()
        .child(body.child(head).child(people).child(buttons))
}

/// Volume and mute for one person, only for the user.
pub fn volume(m: &State, p: &Person, w: f32, u: f32) -> El {
    let level = m.adjust.unwrap_or(p.volume);
    let h = TOUCH * u;
    let top = row()
        .w(w)
        .center_y()
        .gap(11. * u)
        .child(
            button("left", t!("common-back"), h, u, ink(0.32), |m| {
                m.person = None;
                m.adjust = None
            })
            .key("voice-person-back"),
        )
        .child(portrait(m, p, 48. * u))
        .child(
            label(&p.name, 22. * u, ink(1.))
                .max_w(w - 146. * u)
                .truncate_fade(),
        );
    let bar = el()
        .key("voice-volume")
        .size(w, h)
        .clip_rounded(16. * u)
        .fill(ink(0.32))
        .label(t!(
            "calls-volume-of",
            name = p.name,
            level = decimal(level, 0)
        ))
        .child(
            el().absolute(0., 0.)
                .size(w * (level / 200.).clamp(0., 1.), h)
                .fill(if p.quiet { ink(0.45) } else { blue() }),
        )
        .child(
            // The normal volume.
            el().absolute(w / 2. - u, h * 0.74)
                .size(2. * u, h * 0.26)
                .fill(ink(1.).alpha(0.5)),
        )
        .child(
            row()
                .absolute(0., 0.)
                .size(w, h)
                .center()
                .gap(9. * u)
                .child(icons::symbol(
                    if p.quiet { "silent" } else { "speaker" },
                    26. * u,
                    ink(1.),
                ))
                .child(label(format!("{level:.0}%"), 24. * u, ink(1.))),
        )
        .cursor(rune::Cursor::ResizeEw)
        .on_drag(move |s: &mut Deck, d, tx| {
            tx.instant();
            let m = &mut s.voice;
            if d.cancelled || d.escaped {
                m.adjust = None;
                return;
            }
            let up = matches!(d.phase, rune::Phase::Up);
            m.set_volume((d.x / w).clamp(0., 1.) * 200., up)
        })
        .touch_drag_axis(true);
    let mute = button(
        if p.quiet { "silent" } else { "speaker" },
        if p.quiet {
            t!("calls-unmute-for-me")
        } else {
            t!("calls-mute-for-me")
        },
        w,
        u,
        if p.quiet { red() } else { ink(0.32) },
        State::toggle_person,
    )
    .key("voice-person-mute");
    col().w(w).gap(8. * u).child(top).child(bar).child(mute)
}
