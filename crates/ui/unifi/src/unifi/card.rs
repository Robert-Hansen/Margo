//! What the card says, for what somebody would miss otherwise.
use super::*;
use needs::Need;

/// The first screen with a kind of widget, and whether the open one has it too.
fn screens(s: &Deck, kind: usize) -> Option<(usize, bool)> {
    let has = |page: &Vec<layout::Widget>| page.iter().any(|r| r.kind == kind);
    let first = s.layouts.iter().position(has)?;
    Some((
        first,
        s.layouts
            .get(s.page)
            .is_some_and(|page| layout::seen(page).any(|r| r.kind == kind)),
    ))
}

/// What the card tells, and the screen with more about it. Somebody at the door and water
/// need no card where a widget already shows them.
fn alerts(s: &Deck) -> Vec<(Alert, Option<usize>)> {
    let mut all = Vec::new();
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
        all.push((alert, Some(page)));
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
        all.push((alert, Some(page)));
    }
    all.extend(t.alerts.iter().map(|a| (a.clone(), None)));
    all
}

/// Whether something waits to be seen, on a card or in a widget.
pub fn waits(s: &Deck) -> bool {
    if !alerts(s).is_empty() {
        return true;
    }
    let bell = screens(s, kinds::UNIFI_BELL).is_some();
    let rooms = screens(s, kinds::UNIFI_ROOMS).is_some();
    let hub = s.links.lock().unwrap();
    bell && hub.unifi.ringing().is_some() || rooms && hub.unifi.leak().is_some()
}

pub fn needs(s: &Deck) -> Vec<Need> {
    let one = |(a, page): (Alert, Option<usize>)| {
        let words = [a.title.clone(), parts::ago(a.at)];
        // One thing can tell several, and ring again.
        let name = format!("unifi-{}-{}-{}", a.glyph, a.id, a.at);
        let mut need = Need::new(name, a.glyph, words);
        // Somebody at the door does not wait for long.
        need.loud = a.urgent || page.is_some();
        need.urgent = a.urgent;
        need.picture = s.links.lock().unwrap().unifi.stills.get(&a.id).cloned();
        if let Some(page) = page {
            need = need.main("unifi-alert-show", t!("common-show"), move |s| {
                change_screen(s, page)
            })
        }
        let seen = move |s: &mut Deck| act(s, |hub| hub.unifi.saw(&a.id));
        need.other("unifi-alert-seen", t!("unifi-seen"), seen)
    };
    alerts(s).into_iter().map(one).collect()
}
