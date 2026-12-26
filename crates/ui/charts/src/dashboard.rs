pub use margo_ui_kit::dashboard::*;

use super::*;

pub fn sensor_picker(
    s: &Deck,
    k: &Kit,
    layer: &mut Vec<El>,
    sensors: &[devices::Sensor],
    slot: usize,
    name: &str,
    key: &str,
    width: f32,
    menu_width: f32,
    choose: impl Fn(&mut Deck, &str) + 'static,
) -> (El, String) {
    let options: Vec<_> = sensors
        .iter()
        .map(|m| {
            let (device, metric) = m.name.rsplit_once(" · ").unwrap_or(("", &m.name));
            rune_kit::ComboboxOption::new(m.key.as_str(), metric).detail(device)
        })
        .collect();
    let values: std::collections::HashMap<_, _> = sensors
        .iter()
        .map(|m| (m.key.clone(), m.display()))
        .collect();
    let current = values
        .get(key)
        .cloned()
        .unwrap_or_else(|| t!("common-unavailable").into());
    let select = controls::select(
        ["sensor-a", "sensor-b", "sensor-c", "sensor-d"][slot],
        &s.sensors[slot],
        &options,
        move |s: &mut Deck| &mut s.sensors[slot],
    )
    .label(name)
    .width(width)
    .menu_width(menu_width.max(440.))
    .option_trailing(move |option, _| values.get(&option.id).map(|v| body(v.clone())))
    .placeholder(t!("sensors-select"))
    .current(Some(key))
    .search_placeholder(t!("sensors-search"))
    .search_label(t!("sensors-search"))
    .empty_message(t!("sensors-no-match"))
    .on_choose(move |s, id, _| {
        choose(s, id);
        save(s)
    })
    .build_select(s, k, layer);
    // The device has a line of its own, where its whole name fits.
    let device = sensors
        .iter()
        .find(|m| m.key == key)
        .and_then(|m| m.name.rsplit_once(" · "))
        .map(|(device, _)| muted(device).w_full().wrap());
    let select = col().w(width).gap(6.).child(select).children(device);
    (select, current)
}
