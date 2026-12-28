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
pub fn monitor(_: u32) -> Vec<Sensor> {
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

/// Asks Libre Hardware Monitor. Newer versions have a small web server on this PC, older ones
/// tell Windows, which only PowerShell can read. `missed` counts the questions without an answer.
#[cfg(windows)]
pub fn monitor(missed: u32) -> Vec<Sensor> {
    static SHELL: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
    let script = include_str!("monitors.ps1");
    let shell = || {
        telemetry::run(
            r"WindowsPowerShell\v1.0\powershell.exe",
            &["-NoProfile", "-NonInteractive", "-Command", script],
        )
        .map_or_default(|json| monitor_rows(&json))
    };
    let web = || web(8085).map_or_default(|json| web_rows(&json));
    either(&mut SHELL.lock().unwrap(), missed, web, shell)
}

/// Starting PowerShell takes long, so it only goes first where it had the answer last time, and
/// is asked rarely where nobody ever answers.
#[cfg(any(windows, test))]
fn either(
    first: &mut bool,
    missed: u32,
    web: impl Fn() -> Vec<Sensor>,
    shell: impl Fn() -> Vec<Sensor>,
) -> Vec<Sensor> {
    for way in [*first, !*first] {
        if way && !*first && !missed.is_multiple_of(12) {
            continue;
        }
        let list = if way { shell() } else { web() };
        if !list.is_empty() {
            *first = way;
            return list;
        }
    }
    vec![]
}

/// What the web server of Libre Hardware Monitor answers.
#[cfg(windows)]
fn web(port: u16) -> Option<String> {
    use std::{
        net::{Ipv4Addr, TcpStream},
        time::Duration,
    };

    let address = (Ipv4Addr::LOCALHOST, port).into();
    let stream = TcpStream::connect_timeout(&address, Duration::from_secs(1)).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    ask(stream, port)
}

/// Asks for the page with all sensors.
#[cfg(any(windows, test))]
fn ask(mut stream: impl std::io::Read + std::io::Write, port: u16) -> Option<String> {
    use std::io::Read;

    // With this old version, the answer comes in one piece and then ends.
    let request = format!("GET /data.json HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    let mut answer = Vec::new();
    stream.take(1 << 24).read_to_end(&mut answer).ok()?;
    let answer = String::from_utf8_lossy(&answer);
    let (head, body) = answer.split_once("\r\n\r\n")?;
    (head.split(' ').nth(1) == Some("200")).then(|| body.to_owned())
}

/// A number with its unit, such as "1,2 MB/s", in the unit that sensors of this kind have here.
fn amount(text: &str, kind: &str) -> Option<f64> {
    let mut words = text.split_whitespace();
    let value: f64 = words.next()?.replace(',', ".").parse().ok()?;
    let unit = words.next().unwrap_or_default();
    if unit == "°F" {
        return Some((value - 32.) / 1.8);
    }
    let own = match kind {
        "Throughput" => 0,
        "SmallData" => 2,
        "Data" => 3,
        _ => return Some(value),
    };
    let sizes = ["B", "KB", "MB", "GB", "TB"];
    let size = unit.trim_end_matches("/s").to_uppercase();
    let size = sizes.iter().position(|s| *s == size);
    Some(value * 1024f64.powi(size.map_or(0, |size| size as i32 - own)))
}

/// The tree of devices and sensors that Libre Hardware Monitor offers.
pub fn web_rows(json: &str) -> Vec<Sensor> {
    use serde_json::{Value, json};

    fn walk(node: &Value, device: &str, rows: &mut Vec<Value>) {
        let name = node["Text"].as_str().unwrap_or_default();
        if let (Some(key), Some(kind)) = (node["SensorId"].as_str(), node["Type"].as_str()) {
            // Newer versions also tell the number itself. The other one is written for people.
            let raw = &node["RawValue"];
            let read = |v: &Value| amount(v.as_str()?, kind);
            let value = raw.as_f64().or_else(|| read(raw));
            if let Some(value) = value.or_else(|| read(&node["Value"])) {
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
    fn powershell_rests_while_the_web_server_answers() {
        use std::cell::Cell;

        let some = || {
            super::monitor_rows(
                r#"[{"key":"/cpu","kind":"Load","value":4,"device":"CPU","name":"Total"}]"#,
            )
        };
        let (webs, shells) = (Cell::new(0), Cell::new(0));
        let mut first = false;
        let mut ask = |missed: u32, web: bool, shell: bool| {
            let list = super::either(
                &mut first,
                missed,
                || {
                    webs.set(webs.get() + 1);
                    if web { some() } else { vec![] }
                },
                || {
                    shells.set(shells.get() + 1);
                    if shell { some() } else { vec![] }
                },
            );
            (list.len(), webs.take(), shells.take())
        };
        assert_eq!(ask(0, true, false), (1, 1, 0));
        assert_eq!(ask(0, true, false), (1, 1, 0));
        // Where nobody answers, PowerShell starts only now and then.
        assert_eq!(ask(13, false, true), (0, 1, 0));
        // An older version is found once, and then asked at once.
        assert_eq!(ask(24, false, true), (1, 1, 1));
        assert_eq!(ask(0, false, true), (1, 0, 1));
        assert_eq!(ask(1, false, false), (0, 1, 1));
    }

    #[test]
    fn the_web_server_answers_without_another_program() {
        use std::io::{Cursor, Read, Result, Write};

        /// A connection without a network, which could fail for its own reasons.
        struct Line(Vec<u8>, Cursor<String>);

        impl Write for &mut Line {
            fn write(&mut self, data: &[u8]) -> Result<usize> {
                self.0.write(data)
            }

            fn flush(&mut self) -> Result<()> {
                Ok(())
            }
        }

        impl Read for &mut Line {
            fn read(&mut self, data: &mut [u8]) -> Result<usize> {
                self.1.read(data)
            }
        }

        let ask = |status: &str| {
            let answer = format!("HTTP/1.1 {status}\r\nServer: x\r\n\r\n61 °C");
            let mut line = Line(Vec::new(), Cursor::new(answer));
            let body = super::ask(&mut line, 8085);
            assert!(line.0.starts_with(b"GET /data.json HTTP/1.0\r\n"));
            assert!(line.0.ends_with(b"\r\n\r\n"));
            body
        };
        assert_eq!(ask("200 OK").as_deref(), Some("61 °C"));
        assert_eq!(ask("401 Unauthorized"), None);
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

    #[test]
    fn the_unit_of_a_sensor_may_change() {
        let near = |text, kind, expected: f64| {
            let found = super::amount(text, kind).unwrap();
            assert!((found - expected).abs() < 0.01, "{text}: {found}");
        };
        near("1,5 MB/s", "Throughput", 1_572_864.);
        near("2.0 KB/s", "Throughput", 2048.);
        near("812 B/s", "Throughput", 812.);
        near("812", "Throughput", 812.);
        near("1.5 TB", "Data", 1536.);
        near("512 MB", "SmallData", 512.);
        near("141.8 °F", "Temperature", 61.);
        near("4200 MHz", "Clock", 4200.);
        assert_eq!(super::amount("-", "Load"), None);
        let list = super::web_rows(
            r#"{"Text":"Read","SensorId":"/x","Type":"Throughput","Value":"1.2 MB/s","RawValue":"1300000"}"#,
        );
        assert_eq!(list[0].value, Some(1_300_000.));
    }
}
