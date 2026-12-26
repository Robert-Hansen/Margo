use super::*;
#[cfg(windows)]
use windows::{
    Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives},
    core::PCWSTR,
};

#[cfg(not(windows))]
pub fn mapped() -> Vec<(String, u64, u64)> {
    vec![]
}

#[cfg(windows)]
pub fn mapped() -> Vec<(String, u64, u64)> {
    // SAFETY: It takes nothing and only answers a number.
    let mask = unsafe { GetLogicalDrives() };
    let mut list = Vec::new();
    for i in 0..26 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let root = format!("{}:\\", (b'A' + i) as char);
        let wide: Vec<_> = root.encode_utf16().chain([0]).collect();
        let p = PCWSTR(wide.as_ptr());
        let (mut free, mut total) = (0, 0);
        // 4 is DRIVE_REMOTE.
        // SAFETY: `p` ends in zero, and `wide` lives through both calls.
        if unsafe { GetDriveTypeW(p) } == 4
            // SAFETY: As above, and there is room for both numbers.
            && unsafe { GetDiskFreeSpaceExW(p, Some(&mut free), Some(&mut total), None) }.is_ok()
            && total > 0
        {
            list.push((root, free, total))
        }
    }
    list
}

pub fn space(bytes: u64) -> String {
    if bytes >= 1_000_000_000_000 {
        format!("{} TB", decimal(bytes as f64 / 1e12, 2))
    } else {
        format!("{} GB", decimal(bytes as f64 / 1e9, 1))
    }
}

#[derive(Clone, Debug)]
pub struct Sensor {
    pub key: String,
    pub name: String,
    pub short: String,
    pub value: Option<f32>,
    pub unit: &'static str,
    pub max: f32,
}

impl Sensor {
    pub fn display(&self) -> String {
        self.value.map_or(t!("common-unavailable").into(), |v| {
            format!("{v:.0} {}", self.unit)
        })
    }
}

/// What NVIDIA's own tool tells about its cards. It comes with their driver.
pub fn nvidia() -> Vec<Sensor> {
    let Some(raw) = telemetry::run(
        "nvidia-smi.exe",
        &[
            "--query-gpu=uuid,name,temperature.gpu,utilization.gpu,utilization.memory,memory.used,memory.total,power.draw,fan.speed,clocks.gr,clocks.mem,power.limit",
            "--format=csv,noheader,nounits",
        ],
    ) else {
        return vec![];
    };
    let mut all = vec![];
    for (i, line) in raw.lines().enumerate() {
        let a: Vec<_> = line.split(',').map(str::trim).collect();
        if a.len() < 12 {
            continue;
        }
        let read = |n: usize| a[n].parse::<f32>().ok();
        for (j, (title, unit, max)) in [
            (t!("common-temperature"), "°C", 100.),
            (t!("sensors-gpu-load"), "%", 100.),
            (t!("sensors-memory-load"), "%", 100.),
            (t!("sensors-vram-used"), "MiB", read(6).unwrap_or(0.)),
            (t!("sensors-vram-total"), "MiB", 0.),
            (t!("sensors-power"), "W", read(11).unwrap_or(0.)),
            (t!("sensors-fan"), "%", 100.),
            (t!("sensors-graphics-clock"), "MHz", 0.),
            (t!("sensors-memory-clock"), "MHz", 0.),
            (t!("sensors-power-limit"), "W", 0.),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(value) = read(j + 2) {
                let key = if i == 0 && j < 2 {
                    ["gpu-temp", "gpu-load"][j].into()
                } else {
                    format!("{}-{j}", a[0])
                };
                all.push(Sensor {
                    key,
                    name: format!("{} · {title}", a[1]),
                    short: title.into(),
                    value: Some(value),
                    unit,
                    max,
                })
            }
        }
    }
    all
}

// Read the names and identifiers published by running hardware monitor providers.
// The script is fixed, with no widget or feed text interpolated into it.
#[cfg(not(windows))]
pub fn monitor() -> Vec<Sensor> {
    let all = sysinfo::Components::new_with_refreshed_list();
    temperatures(
        all.iter()
            .filter_map(|c| Some((c.label().to_owned(), c.temperature()?)))
            .collect(),
    )
}

/// The sensors Linux and macOS share by themselves, with those of the processor marked.
#[cfg(any(not(windows), test))]
pub fn temperatures(mut all: Vec<(String, f32)>) -> Vec<Sensor> {
    all.retain(|(name, value)| !name.is_empty() && (1. ..150.).contains(value));
    all.sort_by(|a, b| a.0.cmp(&b.0));
    let processor = |name: &str| {
        let name = name.to_lowercase();
        // The drivers of AMD, Intel and small boards, then the names on a Mac.
        ["k10temp", "zenpower", "coretemp", "cpu", "tdie", "tctl"]
            .iter()
            .any(|part| name.contains(part))
    };
    let own: Vec<f32> = all
        .iter()
        .filter(|s| processor(&s.0))
        .map(|s| s.1)
        .collect();
    if own.len() > 1 {
        let average = own.iter().sum::<f32>() / own.len() as f32;
        all.push((t!("sensors-cpu-average").into(), average))
    }
    let mut list: Vec<Sensor> = Vec::new();
    let mut seen = std::collections::HashMap::new();
    for (name, value) in all {
        let group = if processor(&name) { "cpu" } else { "board" };
        let twins = seen.entry(name.clone()).or_insert(0);
        list.push(Sensor {
            key: match *twins {
                0 => format!("hw:/{group}/{name}"),
                n => format!("hw:/{group}/{name}#{n}"),
            },
            name: t!("sensors-temperature-of", name = name),
            short: name,
            value: Some(value),
            unit: "°C",
            max: 100.,
        });
        *twins += 1
    }
    list
}

#[cfg(windows)]
pub fn monitor() -> Vec<Sensor> {
    let script = include_str!("monitors.ps1");
    let Some(json) = telemetry::run(
        r"WindowsPowerShell\v1.0\powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    ) else {
        return vec![];
    };
    let list = monitor_rows(&json);
    if !list.is_empty() {
        return list;
    }
    // Newer versions share their sensors through a small web server on this PC.
    telemetry::run(
        "curl.exe",
        &[
            "-q",
            "-fsS",
            "--noproxy",
            "*",
            "--max-time",
            "2",
            "http://127.0.0.1:8085/data.json",
        ],
    )
    .map_or_default(|json| web_rows(&json))
}

/// The tree of devices and sensors that Libre Hardware Monitor offers.
pub fn web_rows(json: &str) -> Vec<Sensor> {
    use serde_json::{Value, json};

    fn walk(node: &Value, device: &str, rows: &mut Vec<Value>) {
        let name = node["Text"].as_str().unwrap_or_default();
        if let (Some(key), Some(kind)) = (node["SensorId"].as_str(), node["Type"].as_str()) {
            let text = node["Value"].as_str().unwrap_or_default();
            let number = text.split_whitespace().next().unwrap_or_default();
            if let Ok(value) = number.replace(',', ".").parse::<f64>() {
                rows.push(json!({"key":key,"name":name,"device":device,"kind":kind,"value":value}))
            }
        }
        // Only devices have an id of their own.
        let device = if node["HardwareId"].is_string() {
            name
        } else {
            device
        };
        for child in node["Children"].as_array().into_iter().flatten() {
            walk(child, device, rows)
        }
    }

    let mut rows = Vec::new();
    if let Ok(tree) = serde_json::from_str::<Value>(json) {
        walk(&tree, "Hardware", &mut rows)
    }
    monitor_rows(&Value::Array(rows).to_string())
}

pub fn monitor_rows(json: &str) -> Vec<Sensor> {
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap_or_default();
    let mut list = rows
        .iter()
        .filter_map(|r| {
            let kind = r["kind"].as_str()?;
            let unit = match kind {
                "Temperature" => "°C",
                "Load" | "Control" | "Level" | "Humidity" => "%",
                "Voltage" => "V",
                "Clock" => "MHz",
                "Fan" => "RPM",
                "Power" => "W",
                "Data" => "GB",
                "SmallData" => "MB",
                "Current" => "A",
                "Throughput" => "B/s",
                "Flow" => "L/h",
                "Energy" => "mWh",
                "Frequency" => "Hz",
                _ => "",
            };
            let short = r["name"].as_str()?.to_owned();
            let device = r["device"].as_str().unwrap_or(t!("sensors-hardware"));
            Some(Sensor {
                key: format!("hw:{}", r["key"].as_str()?),
                name: format!("{device} · {short} ({kind})"),
                short,
                value: Some(r["value"].as_f64()? as f32),
                unit,
                max: if matches!(unit, "%" | "°C") {
                    100.
                } else {
                    0.
                },
            })
        })
        .collect::<Vec<_>>();
    list.sort_by(|a, b| a.key.cmp(&b.key));
    list
}

/// Longer names do not fit on a gauge.
pub const LABEL: usize = 24;

pub fn tidy(name: &str) -> String {
    name.trim().chars().take(LABEL).collect()
}

#[cfg(test)]
mod tests {

    #[test]
    fn monitor_uses_device_and_sensor_names() {
        let list = super::monitor_rows(
            r#"[{"key":"/cpu/temperature/1","kind":"Temperature","value":45.3,"device":"AMD Ryzen","name":"CPU package"}]"#,
        );
        assert_eq!(list[0].name, "AMD Ryzen · CPU package (Temperature)");
        assert_eq!(list[0].unit, "°C")
    }

    #[test]
    fn temperatures_of_other_systems() {
        let row = |name: &str, value| (name.to_owned(), value);
        let all = super::temperatures(vec![
            row("nvme Composite", 38.),
            row("k10temp Tctl", 61.),
            row("k10temp Tccd1", 55.),
            row("acpitz", 0.),
            row("nvme Composite", 41.),
        ]);
        assert_eq!(all.len(), 5);
        assert!(all.iter().any(|s| s.key == "hw:/cpu/k10temp Tctl"));
        assert!(all.iter().any(|s| s.key == "hw:/board/nvme Composite#1"));
        let average = all.iter().find(|s| s.short == "CPU average").unwrap();
        assert_eq!(average.value, Some(58.));
        assert!(super::temperatures(vec![]).is_empty());
    }

    #[test]
    fn sensors_from_the_web_server() {
        let list = super::web_rows(
            r#"{"Text":"Sensor","Children":[{"Text":"PC","Children":[{"Text":"AMD Ryzen 9","HardwareId":"/amdcpu/0","Children":[{"Text":"Temperatures","Children":[{"Text":"Core (Tctl/Tdie)","Value":"61,4 °C","SensorId":"/amdcpu/0/temperature/2","Type":"Temperature","Children":[]},{"Text":"Broken","Value":"-","SensorId":"/x","Type":"Temperature","Children":[]}]}]}]}]}"#,
        );
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].value, Some(61.4));
        assert_eq!(list[0].key, "hw:/amdcpu/0/temperature/2");
        assert!(super::web_rows("<html>").is_empty());
    }
}
