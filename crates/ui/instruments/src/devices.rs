pub use margo_ui_charts::devices::*;

use super::*;

pub fn drive(s: &Deck, id: u64, n: usize) -> Option<&(String, u64, u64)> {
    if let Some((path, _)) = s.work.config(id) {
        s.data.drives.iter().find(|r| r.0 == path)
    } else {
        s.data.drives.get(n)
    }
}

pub fn drives(s: &Deck, r: layout::Widget, k: &Kit, layer: &mut Vec<El>) -> El {
    let options: Vec<_> = s
        .data
        .drives
        .iter()
        .map(|(path, free, _)| {
            let kind = if s.data.remote.contains(path) {
                t!("charts-network")
            } else {
                t!("sensors-local")
            };
            rune_kit::ComboboxOption::new(
                path.as_str(),
                t!(
                    "sensors-drive-free",
                    path = path,
                    kind = kind,
                    free = space(*free)
                ),
            )
        })
        .collect();
    let menu = controls::select("drive", &s.keyboard_menu, &options, |s: &mut Deck| {
        &mut s.keyboard_menu
    })
    .label(t!("sensors-drive"))
    .current(drive(s, r.id, r.mode as usize).map(|d| d.0.as_str()))
    .search_placeholder(t!("sensors-search-drives"))
    .search_label(t!("sensors-search-drives"))
    .empty_message(t!("sensors-no-drives"))
    .on_choose(|s, path, _| {
        let id = ensure(s);
        s.work.set(id, path.into(), 0);
        save(s)
    })
    .build_select(s, k, layer);
    setting(t!("sensors-drive"), t!("sensors-drive-help"), menu)
}

/// The name to show for a sensor.
pub fn title<'a>(own: &'a str, sensor: Option<&'a Sensor>) -> &'a str {
    if own.is_empty() {
        sensor.map_or(t!("common-unavailable"), |m| m.short.as_str())
    } else {
        own
    }
}

pub fn relabel(s: &mut Deck, region: usize, j: usize, name: &str) {
    let id = ensure(s);
    let (keys, style, rules) = readings(s, id, region);
    let mut labels = labels(s, id);
    labels[j] = tidy(name);
    write(
        s,
        id,
        Settings {
            keys,
            rules,
            labels,
        },
        style,
    );
}

/// Gives sensor `j` another name. An empty one brings back its own.
fn rename(s: &mut Deck, j: usize, name: &str, chart: bool) {
    if name.is_empty() {
        s.edit.labels[j] = Default::default()
    }
    if chart {
        charts::panel::relabel(s, j, name)
    } else {
        relabel(s, s.region, j, name)
    }
    save(s)
}

/// Where the user types another name for sensor `j`. The display follows each letter.
pub fn label_field(s: &Deck, k: &Kit, j: usize, name: &str, key: &str, chart: bool) -> El {
    let sensors = catalogue(s);
    let own = title("", sensors.iter().find(|m| m.key == key)).to_owned();
    let mut field = controls::field(t!("sensors-label-of", name = name), &s.edit.labels[j]);
    if !s.edit.labels[j].text.is_empty() {
        field = controls::clearable(
            field,
            t!("sensors-own-name"),
            format!("sensor-label-{j}"),
            move |s| rename(s, j, "", chart),
        );
    }
    field
        .placeholder(own)
        .max_len(LABEL)
        .on_edit(move |s: &mut Deck| &mut s.edit.labels[j])
        .on_change(move |s: &mut Deck, _| {
            let name = s.edit.labels[j].text.clone();
            rename(s, j, &name, chart)
        })
        .build(k)
        .key(format!("sensor-label-{j}"))
}

pub fn readings(
    s: &Deck,
    id: u64,
    region: usize,
) -> ([String; MAX_SENSORS], u8, Vec<thresholds::Rule>) {
    let ([a, b], mut flags) = defaults(s, region);
    let mut keys = [a, b, String::new(), String::new()];
    if let Some((names, style)) = s.work.config(id)
        && let Ok(settings) = serde_json::from_str::<Settings>(&names)
    {
        return (settings.keys, style, settings.rules);
    } else if let Some((names, style)) = s.work.config(id)
        && let Ok(saved) = serde_json::from_str::<Vec<String>>(&names)
        && matches!(saved.len(), 2 | MAX_SENSORS)
    {
        for (slot, key) in keys.iter_mut().zip(saved) {
            *slot = key;
        }
        flags = style;
    }
    for j in 2..MAX_SENSORS {
        if keys[j].is_empty() {
            keys[j] = ["cpu", "ram", "free", "used", "swap"]
                .into_iter()
                .find(|key| !keys.iter().any(|k| k == key))
                .unwrap_or("cpu")
                .into();
        }
    }
    (keys, flags, Vec::new())
}

pub fn store(
    s: &Deck,
    id: u64,
    keys: [String; MAX_SENSORS],
    style: u8,
    rules: Vec<thresholds::Rule>,
) {
    let labels = labels(s, id);
    write(
        s,
        id,
        Settings {
            keys,
            rules,
            labels,
        },
        style,
    )
}

fn write(s: &Deck, id: u64, settings: Settings, style: u8) {
    s.work
        .set(id, serde_json::to_string(&settings).unwrap(), style)
}

fn defaults(s: &Deck, region: usize) -> ([String; 2], u8) {
    (
        [0, 1].map(|j| {
            let key =
                ["gpu-temp", "gpu-load", "ram", "cpu"][s.options.sensors[region][j] as usize % 4];
            if key.starts_with("gpu-") && !s.data.gpu_metrics.iter().any(|m| m.key == key) {
                let unit = if key == "gpu-temp" { "°C" } else { "%" };
                if let Some(m) = s
                    .data
                    .hardware
                    .iter()
                    .find(|m| m.unit == unit && m.key.to_ascii_lowercase().contains("gpu"))
                {
                    return m.key.clone();
                }
                return if key == "gpu-temp" {
                    "cpu".into()
                } else {
                    "ram".into()
                };
            }
            key.into()
        }),
        s.options.sensor_styles[region],
    )
}

pub fn change(s: &mut Deck, region: usize, j: usize, key: Option<&str>, style: Option<usize>) {
    let id = ensure(s);
    let (mut keys, mut flags, rules) = readings(s, id, region);
    let mut labels = labels(s, id);
    if let Some(key) = key
        && keys[j] != key
    {
        keys[j] = key.into();
        // The name was meant for the other sensor.
        labels[j].clear();
        s.edit.labels[j] = rune::TextEdit::new("");
    }
    if let Some(style) = style {
        flags = (flags & !(1 << j)) | ((style as u8) << j)
    }
    write(
        s,
        id,
        Settings {
            keys,
            rules,
            labels,
        },
        flags,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_without_labels_still_open() {
        let s = init();
        let old = r#"{"keys":["a","b","c","d"],"rules":[]}"#;
        s.work.set(5, old.into(), 1);
        assert_eq!(readings(&s, 5, 0).0[0], "a");
        assert!(labels(&s, 5).iter().all(String::is_empty));
        assert_eq!(title("", None), "Unavailable");
        assert_eq!(title("Card", None), "Card");
    }

    #[test]
    #[ignore = "Uses local hardware"]
    fn inspect_hardware() {
        let devices = super::nvidia();
        let drives = super::mapped();
        println!("{} GPU metrics, mapped drives {:?}", devices.len(), drives);
    }
}
