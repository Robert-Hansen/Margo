//! Which kinds of things a widget shows. A home can have hundreds.
use super::*;
use controls::setting;
use rune_kit::Kit;

pub const SCENES: &str = "scenes";

/// The name that the settings keep for a kind that is left out.
pub fn key(sort: Sort) -> &'static str {
    match sort {
        Sort::Heat => "heat",
        Sort::Lock => "locks",
        Sort::Cover => "covers",
        Sort::Light => "lights",
        Sort::Plug | Sort::Fan => "plugs",
        Sort::Vacuum => "vacuums",
        Sort::Sensor => "sensors",
    }
}

/// Shows a kind in a widget, or leaves it out.
fn show(s: &mut Deck, id: u64, key: &str, on: bool) {
    let old = s.work.config(id).unwrap_or_default().0;
    let mut hidden: Vec<_> = old
        .split(',')
        .filter(|k| !k.is_empty() && *k != key)
        .collect();
    if !on {
        hidden.push(key)
    }
    s.work.set(id, hidden.join(","), 0);
    save(s)
}

pub fn settings(s: &Deck, id: u64, k: &Kit) -> Vec<El> {
    let hidden = s.work.config(id).unwrap_or_default().0;
    let kinds = [
        (key(Sort::Heat), t!("house-kind-heat")),
        (key(Sort::Lock), t!("house-kind-locks")),
        (key(Sort::Cover), t!("house-kind-covers")),
        (key(Sort::Light), t!("widgets-lights")),
        (key(Sort::Plug), t!("house-kind-plugs")),
        (key(Sort::Vacuum), t!("house-kind-vacuums")),
        (key(Sort::Sensor), t!("house-kind-sensors")),
        (SCENES, t!("house-scenes")),
    ];
    let rows = kinds.into_iter().map(|(key, name)| {
        let on = !hidden.split(',').any(|h| h == key);
        let toggle = controls::toggle(name, on)
            .on_toggle(move |s: &mut Deck| show(s, id, key, !on))
            .build(k)
            .key(format!("house-{key}"));
        setting(name, "", toggle)
    });
    rows.collect()
}
