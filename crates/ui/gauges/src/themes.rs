//! Hands the sensors and the clock of a widget to the theme of its screen.
pub use margo_ui_instruments::themes::*;
pub use margo_ui_instruments::themes::{accent, shows};

use super::*;

/// The widgets a theme draws in its own way, over their whole area.
pub fn face(s: &Deck, item: layout::Widget, w: f32, h: f32, u: f32) -> Option<El> {
    let design = now()?.theme.design();
    match item.kind {
        kinds::SENSORS | kinds::SENSOR_VALUES => {
            let value =
                |id, slot, digits, font, c: Color| updates::value_in(s, id, slot, digits, font, c);
            Some(design.sensors(&value, &readings(s, item), w, h, u))
        }
        kinds::CLOCK | kinds::CLOCK_FACE if item.style == 0 => design.clock(
            &Stamp::new(s.options.twelve, s.options.seconds, !s.options.numeric),
            w,
            h,
        ),
        _ => None,
    }
}

fn readings(s: &Deck, item: layout::Widget) -> Vec<Reading> {
    let sensors = devices::catalogue(s);
    let mask = devices::sensor_mask(item.mode);
    let (keys, plain, rules) = devices::readings(s, item.id, item.kind - kinds::SENSORS);
    let labels = devices::labels(s, item.id);
    (0..devices::MAX_SENSORS)
        .filter(|j| mask & (1 << j) != 0)
        .map(|slot| {
            let sensor = sensors.iter().find(|m| m.key == keys[slot]);
            let alert = sensor.and_then(|m| thresholds::active(&rules, slot, m));
            let target = studio::threshold_target(slot);
            let max = sensor.map_or(0., |m| m.max);
            let ranged = max > 0. && plain & (1 << slot) == 0;
            let value = sensor.and_then(|m| m.value);
            let part = ranged.then(|| {
                value.map_or(0f32.into(), |v| {
                    charts::motion::glide(
                        s,
                        ("dial", item.id, slot, sensor.map(|m| &m.key)),
                        (v / max).clamp(0., 1.),
                    )
                })
            });
            let guides = match sensor {
                Some(m) if ranged && studio::show_guides(slot) => {
                    thresholds::Bands::new(&rules, slot, &m.key, 0., max)
                        .guides()
                        .collect()
                }
                _ => Vec::new(),
            };
            Reading {
                id: item.id,
                slot,
                digits: value.map_or("—".into(), |v| format!("{v:.0}")),
                unit: value.and(sensor).map_or("", |m| m.unit),
                name: thresholds::marked(
                    devices::title(&labels[slot], sensor),
                    alert,
                    studio::show_arrows(slot),
                ),
                part,
                graphic: alert
                    .filter(|_| target != thresholds::Target::Number)
                    .map(margo_ui_instruments::thresholds::Rule::color),
                number: alert
                    .filter(|_| !ranged || target != thresholds::Target::Graphic)
                    .map(margo_ui_instruments::thresholds::Rule::color),
                guides,
            }
        })
        .collect()
}
