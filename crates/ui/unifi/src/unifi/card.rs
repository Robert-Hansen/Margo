//! The card at the top of the display, for what somebody would miss otherwise.
use super::*;

/// The first screen with a kind of widget, and whether the open one has it too.
fn screens(s: &Deck, kind: usize) -> Option<(usize, bool)> {
    let has = |page: &Vec<layout::Widget>| page.iter().any(|r| r.kind == kind);
    let first = s.layouts.iter().position(has)?;
    Some((first, s.layouts.get(s.page).is_some_and(has)))
}

/// What the card tells now, and the screen with more about it. Somebody at the door and water
/// need no card where a widget already shows them.
fn alert(s: &Deck) -> Option<(Alert, Option<usize>)> {
    let away = |kind| {
        screens(s, kind)
            .filter(|(_, here)| !here)
            .map(|(page, _)| page)
    };
    let hub = s.links.lock().unwrap();
    let t = &hub.unifi;
    if let Some(r) = t.leak()
        && let Some(page) = away(kinds::UNIFI_ROOMS)
    {
        let alert = Alert {
            id: r.id.clone(),
            glyph: "drop",
            title: t!("unifi-water-in", place = r.name),
            at: r.leak.unwrap_or_else(now),
            urgent: true,
        };
        return Some((alert, Some(page)));
    }
    if let Some(r) = t.ringing()
        && let Some(page) = away(kinds::UNIFI_BELL)
    {
        let alert = Alert {
            id: r.id.clone(),
            glyph: "bell",
            title: t!("unifi-somebody").into(),
            at: r.at,
            urgent: false,
        };
        return Some((alert, Some(page)));
    }
    t.alerts.first().map(|a| (a.clone(), None))
}

/// Whether something waits to be seen, on a card or in a widget.
pub fn waits(s: &Deck) -> bool {
    if alert(s).is_some() {
        return true;
    }
    let bell = screens(s, kinds::UNIFI_BELL).is_some();
    let rooms = screens(s, kinds::UNIFI_ROOMS).is_some();
    let hub = s.links.lock().unwrap();
    bell && hub.unifi.ringing().is_some() || rooms && hub.unifi.leak().is_some()
}

pub fn card(s: &Deck, w: f32, h: f32) -> Option<El> {
    let (a, page) = alert(s)?;
    let u = layout::unit(w, h).max(0.5);
    let button = |name: &str, key: &str, fill| {
        el().key(key.to_owned())
            .size(220. * u, 96. * u)
            .center()
            .radius(28. * u)
            .fill(fill)
            .hover(ink(0.6).alpha(0.14))
            .press(ink(0.6).alpha(0.3))
            .role("button")
            .label(name.to_owned())
            .cursor(rune::Cursor::Pointer)
            .child(label(name, 32. * u, themes::over(fill)))
    };
    // The buttons go below the text where there is no room beside it.
    let narrow = w < 1300. * u;
    let (cw, ch) = if narrow {
        (w - 44. * u, 270. * u)
    } else {
        (1280. * u, 150. * u)
    };
    let picture = s.links.lock().unwrap().unifi.stills.get(&a.id).cloned();
    let front_w = if picture.is_some() { 178. } else { 80. };
    let front = el().size(front_w * u, 100. * u);
    let front = if let Some(still) = &picture {
        front
            .clip_rounded(20. * u)
            .pixels_fit(still, rune::SurfaceFit::Fill)
    } else {
        let color = if a.urgent { parts::red() } else { pen::amber() };
        front.center().child(icons::symbol(a.glyph, 56. * u, color))
    };
    let beside = match (narrow, page) {
        (true, _) => 0.,
        (_, Some(_)) => 480.,
        _ => 246.,
    };
    let room = cw - (104. + front_w + beside) * u;
    let size = 38. * (room / u / (pen::width(&a.title, 38.) + 4.)).clamp(0.7, 1.);
    let title = label(&a.title, size * u, ink(1.));
    let text = col()
        .w(room)
        .gap(6. * u)
        .child(title.max_w(room).truncate_fade())
        .child(label(parts::ago(a.at), 27. * u, parts::dim()));
    let mut keys = row().gap(18. * u);
    if let Some(page) = page {
        keys = keys.child(
            button(t!("common-show"), "unifi-alert-show", blue()).on_press(
                move |s: &mut Deck, tx: &mut Tx| {
                    change_screen(s, page);
                    tx.animated()
                },
            ),
        )
    }
    let id = a.id;
    keys = keys.child(
        button(t!("unifi-seen"), "unifi-alert-seen", ink(0.34)).on_press(
            move |s: &mut Deck, tx: &mut Tx| {
                act(s, |hub| hub.unifi.saw(&id));
                tx.animated()
            },
        ),
    );
    let line = if narrow {
        col().py(20. * u)
    } else {
        row().center_y()
    };
    let (edge, color) = if a.urgent {
        (5., parts::red())
    } else {
        (2., ink(0.42))
    };
    Some(
        line.key("unifi-alert")
            .absolute((w - cw) / 2., 22. * u)
            .size(cw, ch)
            .px(30. * u)
            .gap(18. * u)
            .radius(40. * u)
            .fill(ink(0.18).alpha(1.))
            .border(edge * u, color)
            .transition(rune::Transition::opacity())
            .child(row().center_y().gap(22. * u).child(front).child(text))
            .child(el().grow(1.))
            .child(keys),
    )
}
