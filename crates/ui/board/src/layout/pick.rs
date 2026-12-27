//! The list of widgets on the display itself, to add one or to put one in place of another.
use super::*;
use touch::Pick;

/// The widgets of a group that can go there.
pub fn choices(s: &Deck, pick: Pick) -> Vec<usize> {
    let mut list = library::group(s, pick.group);
    if let Some(i) = pick.beside {
        list.retain(|&kind| share(s, i, kind).is_some())
    } else if let Some(i) = pick.instead {
        let now = s.layouts[s.page].get(i).map(|r| r.kind);
        list.retain(|&kind| Some(kind) != now && instead(s, i, kind).is_some())
    } else {
        let room = Room::of(&s.layouts[s.page], s.tall);
        list.retain(|&kind| room.takes(kind, s.tall))
    }
    list
}

fn leave(s: &mut Deck) {
    if let Some(draft) = &mut s.edit.touch {
        draft.pick = None
    }
}

fn take(s: &mut Deck, pick: Pick, kind: usize) {
    leave(s);
    if let Some(i) = pick.beside {
        if let Some((list, at)) = share(s, i, kind) {
            touch::stage(s, list, at)
        }
        return;
    }
    match pick.instead {
        Some(i) => {
            if let Some(list) = instead(s, i, kind) {
                touch::stage(s, list, i)
            }
        }
        None => add(s, kind),
    }
}

fn pressable(part: El, key: String, name: &str) -> El {
    part.hover(ink(0.6).alpha(0.14))
        .press(ink(0.7).alpha(0.24))
        .feedback()
        .cursor(rune::Cursor::Pointer)
        .focusable(true)
        .key(key)
        .role("button")
        .label(name.to_owned())
}

fn groups(s: &Deck, pick: Pick, w: f32, h: f32, u: f32) -> El {
    let mut all = col()
        .size(w, h)
        .gap(6. * u)
        .key("touch-groups")
        .scroll(rune::ScrollSpec::default());
    for group in library::OFTEN..library::GROUPS.len() {
        if choices(s, Pick { group, ..pick }).is_empty() {
            continue;
        }
        let on = group == pick.group;
        let name = library::title(group);
        let part = row()
            .size(w, 48. * u)
            .px(16. * u)
            .center_y()
            .radius(14. * u)
            .fill(ink(if on { 0.38 } else { 0.24 }));
        all = all.child(
            pressable(part, format!("touch-group-{group}"), name)
                .a11y_selected(on)
                .child(fitted(name, 15. * u, w - 32. * u, ink(1.)))
                .on_press(move |s: &mut Deck| {
                    if let Some(draft) = &mut s.edit.touch {
                        draft.pick = Some(Pick { group, ..pick })
                    }
                }),
        )
    }
    all
}

pub fn view(s: &Deck, pick: Pick, w: f32, h: f32) -> El {
    let wide = w > h * 1.2;
    let u = if wide {
        (w / 1000.).min(h / 360.)
    } else {
        w / 520.
    };
    let pad = 18. * u;
    let inner = w - 2. * pad;
    let title = match pick.instead.and_then(|i| s.layouts[s.page].get(i)) {
        _ if pick.beside.is_some() => t!("stacks-add").to_owned(),
        Some(r) => t!("editor-replace", widget = name(r.kind)),
        None => t!("editor-add-widget").to_owned(),
    };
    let back = row()
        .size(124. * u, 48. * u)
        .center()
        .radius(16. * u)
        .fill(ink(0.3));
    let head = row()
        .w(inner)
        .h(48. * u)
        .center_y()
        .child(fitted(&title, 19. * u, inner - 160. * u, ink(1.)))
        .child(el().grow(1.))
        .child(
            pressable(back, "touch-back".into(), t!("common-back"))
                .child(fitted(t!("common-back"), 15. * u, 100. * u, ink(1.)))
                .on_press(leave),
        );
    let top = 78. * u;
    let side = if wide { 210. } else { 150. } * u;
    let room = inner - side - 16. * u;
    let high = h - top - 10. * u;
    let list = choices(s, pick);
    let gap = 12. * u;
    let n = ((room + gap) / (180. * u)).floor().max(1.);
    let card = (room - gap * (n - 1.)) / n;
    let mut cards = col()
        .size(room, high)
        .gap(gap)
        .key(format!("touch-cards-{}", pick.group))
        .scroll(rune::ScrollSpec::default());
    if list.is_empty() {
        let text = label(t!("editor-no-free-space"), 16. * u, ink(0.9));
        cards = cards.child(text.max_w(room).wrap())
    }
    for part in list.chunks(n as usize) {
        let mut line = row().gap(gap);
        for &kind in part {
            line = line.child(choice(s, pick, kind, card, u))
        }
        cards = cards.child(line)
    }
    el().size(w, h)
        .fill(ink(0.17))
        .child(head.absolute(pad, 14. * u))
        .child(groups(s, pick, side, high, u).absolute(pad, top))
        .child(cards.absolute(pad + side + 16. * u, top))
}

fn choice(s: &Deck, pick: Pick, kind: usize, w: f32, u: f32) -> El {
    let h = w * 0.5;
    let part = col()
        .size(w, h + 30. * u)
        .items_center()
        .radius(14. * u)
        .fill(ink(0.24));
    pressable(part, format!("touch-kind-{kind}"), name(kind))
        .child(
            el().size(w, h)
                .center()
                .clip_rounded(14. * u)
                .fill(ink(0.1))
                .child(face(s, kind, w, h)),
        )
        .child(
            row()
                .h(30. * u)
                .center_y()
                .child(fitted(name(kind), 14. * u, w - 14. * u, ink(1.))),
        )
        .on_press(move |s: &mut Deck| take(s, pick, kind))
}
