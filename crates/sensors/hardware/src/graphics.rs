//! Temperature, load and memory of graphics cards from every maker. NVIDIA's own tool tells
//! the most about its cards. All others are read through what the system itself knows.
use crate::devices;
use crate::devices::Sensor;
use margo_platform::{id, language};

/// What one card tells at the moment.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Card {
    pub name: String,
    pub temperature: Option<f32>,
    /// Percent.
    pub load: Option<f32>,
    /// Bytes in use and in total.
    pub memory: Option<(u64, u64)>,
    pub watts: Option<f32>,
    pub fan: Option<f32>,
    pub clock: Option<f32>,
    /// Shares the memory of the computer.
    pub built_in: bool,
}

pub const PARTS: [&str; 7] = [
    id!("common-temperature"),
    id!("sensors-gpu-load"),
    id!("sensors-vram-used"),
    id!("sensors-vram-total"),
    id!("sensors-power"),
    id!("sensors-fan"),
    id!("sensors-graphics-clock"),
];

/// The cards as sensors. The first one is the main card, unless there is one already.
pub fn sensors(mut cards: Vec<Card>, main: bool) -> Vec<Sensor> {
    // A card of its own comes before the one that is part of the processor.
    cards.sort_by_key(|c| c.built_in);
    let mut all = Vec::new();
    for (i, card) in cards.iter().enumerate() {
        let twins = cards[..i].iter().filter(|c| c.name == card.name).count();
        let mebi = |bytes: u64| bytes as f32 / 1_048_576.;
        let total = card.memory.map(|m| mebi(m.1));
        let values = [
            (card.temperature, "°C", 100.),
            (card.load, "%", 100.),
            (card.memory.map(|m| mebi(m.0)), "MiB", total.unwrap_or(0.)),
            (total, "MiB", 0.),
            (card.watts, "W", 0.),
            (card.fan, "RPM", 0.),
            (card.clock, "MHz", 0.),
        ];
        for (j, (value, unit, max)) in values.into_iter().enumerate() {
            let Some(value) = value else { continue };
            let key = if main && i == 0 && j < 2 {
                ["gpu-temp", "gpu-load"][j].into()
            } else {
                format!("gpu:{}:{twins}:{j}", card.name)
            };
            all.push(Sensor {
                key,
                name: format!("{} · {}", card.name, language::text(PARTS[j])),
                short: language::text(PARTS[j]).into(),
                value: Some(value),
                unit,
                max,
            })
        }
    }
    all
}

pub struct Reader {
    pub system: system::Source,
    /// Whether NVIDIA's tool answered the last time.
    pub tool: bool,
    pub turn: u32,
}

impl Reader {
    pub fn open() -> Self {
        Self {
            system: system::Source::open(),
            tool: true,
            turn: 0,
        }
    }

    pub fn read(&mut self) -> Vec<Sensor> {
        // Without the tool, look for it once in a while only.
        let ask = self.tool || self.turn.is_multiple_of(40);
        self.turn = self.turn.wrapping_add(1);
        let mut all = if ask { devices::nvidia() } else { Vec::new() };
        self.tool = !all.is_empty();
        // The tool has told everything about its own cards.
        let tool = self.tool;
        let cards = self
            .system
            .read(|name| !(tool && name.to_lowercase().contains("nvidia")));
        let main = !all.iter().any(|s| s.key.starts_with("gpu-"));
        all.extend(sensors(cards, main));
        all
    }
}

#[cfg(windows)]
pub mod system {
    use super::Card;
    use std::{ffi::c_void, time::Instant};
    use windows::{Wdk::Graphics::Direct3D::*, Win32::Foundation::LUID};

    struct Adapter {
        handle: u32,
        luid: LUID,
        name: String,
        total: u64,
        built_in: bool,
        engines: u32,
        segments: u32,
        /// How long each part of the card has worked, in steps of 100 ns.
        worked: Vec<i64>,
        at: Instant,
    }

    /// The graphics kernel of Windows answers the same questions for every maker.
    pub struct Source {
        list: Vec<Adapter>,
        looked: Instant,
    }

    /// # Safety
    /// `T` has to be the structure that belongs to `kind`.
    unsafe fn ask<T: Default>(handle: u32, kind: KMTQUERYADAPTERINFOTYPE) -> Option<T> {
        let mut data = T::default();
        let mut query = D3DKMT_QUERYADAPTERINFO {
            hAdapter: handle,
            Type: kind,
            pPrivateDriverData: (&raw mut data).cast::<c_void>(),
            PrivateDriverDataSize: size_of::<T>() as u32,
        };
        // SAFETY: The caller chose `T` for this question. `data` outlives the call, and
        // goes with its size.
        unsafe { D3DKMTQueryAdapterInfo(&mut query) }
            .is_ok()
            .then_some(data)
    }

    fn statistics(
        luid: LUID,
        kind: D3DKMT_QUERYSTATISTICS_TYPE,
        part: u32,
    ) -> Option<D3DKMT_QUERYSTATISTICS_RESULT> {
        let query = D3DKMT_QUERYSTATISTICS {
            Type: kind,
            AdapterLuid: luid,
            // Parts of the card and of its memory are both one number in the same place.
            Anonymous: D3DKMT_QUERYSTATISTICS_0 {
                QueryNode: D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: part },
            },
            ..Default::default()
        };
        let mut query = Box::new(query);
        // Windows writes the answer into the same structure.
        // SAFETY: The question is alive, and Windows writes the answer into it.
        unsafe { D3DKMTQueryStatistics(&raw mut *query) }
            .is_ok()
            .then_some(query.QueryResult)
    }

    impl Adapter {
        fn open(info: &D3DKMT_ADAPTERINFO) -> Option<Self> {
            let handle = info.hAdapter;
            let luid = info.AdapterLuid;
            // SAFETY: This type belongs to this question.
            let kind: D3DKMT_ADAPTERTYPE = unsafe { ask(handle, KMTQAITYPE_ADAPTERTYPE) }?;
            // It has to draw, and be neither software nor a display over the network.
            // SAFETY: Both views of it are the same 32 bits.
            let bits = unsafe { kind.Anonymous.Value };
            if bits & 1 == 0 || bits & (1 << 2 | 1 << 6) != 0 {
                return None;
            }
            // SAFETY: This type belongs to this question.
            let words: D3DKMT_ADAPTERREGISTRYINFO =
                unsafe { ask(handle, KMTQAITYPE_ADAPTERREGISTRYINFO) }?;
            let end = words.AdapterString.iter().position(|c| *c == 0)?;
            let name = String::from_utf16_lossy(&words.AdapterString[..end]);
            // SAFETY: This type belongs to this question.
            let size: D3DKMT_SEGMENTSIZEINFO =
                unsafe { ask(handle, KMTQAITYPE_GETSEGMENTSIZE) }.unwrap_or_default();
            let all = statistics(luid, D3DKMT_QUERYSTATISTICS_ADAPTER, 0)?;
            // SAFETY: The question was about the adapter, so this part is filled.
            let all = unsafe { all.AdapterInformation };
            Some(Self {
                handle,
                luid,
                name: name.replace("(TM)", "").replace("(R)", ""),
                total: size.DedicatedVideoMemorySize,
                // Built-in graphics own little memory, if any.
                built_in: size.DedicatedVideoMemorySize < 3 << 30
                    && size.SharedSystemMemorySize > size.DedicatedVideoMemorySize,
                engines: all.NodeCount.min(64),
                segments: all.NbSegments.min(32),
                worked: Vec::new(),
                at: Instant::now(),
            })
        }

        fn read(&mut self) -> Card {
            let worked: Vec<i64> = (0..self.engines)
                .map(|n| {
                    statistics(self.luid, D3DKMT_QUERYSTATISTICS_NODE, n).map_or(0, |r| {
                        // SAFETY: The question was about a node, so this part is filled.
                        unsafe { r.NodeInformation.GlobalInformation.RunningTime }
                    })
                })
                .collect();
            let passed = self.at.elapsed().as_secs_f32().max(0.01) * 1e7;
            self.at = Instant::now();
            // As in the task manager of Windows, the busiest part counts.
            let load = (worked.len() == self.worked.len() && !worked.is_empty()).then(|| {
                let parts = worked.iter().zip(&self.worked);
                let most = parts.map(|(new, old)| (new - old).max(0)).max();
                (most.unwrap_or(0) as f32 / passed * 100.).clamp(0., 100.)
            });
            self.worked = worked;
            let mut used = 0;
            for n in 0..self.segments {
                if let Some(r) = statistics(self.luid, D3DKMT_QUERYSTATISTICS_SEGMENT, n) {
                    // SAFETY: The question was about a segment, so this part
                    // is filled.
                    let part = unsafe { r.SegmentInformation };
                    if part.Aperture == 0 {
                        used += part.BytesResident
                    }
                }
            }
            // SAFETY: This type belongs to this question.
            let now: Option<D3DKMT_ADAPTER_PERFDATA> =
                unsafe { ask(self.handle, KMTQAITYPE_ADAPTERPERFDATA) };
            // Drivers that do not know a value say 0.
            let known = |v: u32| (v > 0).then_some(v as f32);
            Card {
                name: self.name.trim().to_owned(),
                temperature: now
                    .and_then(|p| known(p.Temperature))
                    .map(|t| t / 10.)
                    .filter(|t| *t < 150.),
                load,
                memory: (self.total > 0).then_some((used.min(self.total), self.total)),
                watts: None,
                fan: now.and_then(|p| known(p.FanRPM)),
                clock: None,
                built_in: self.built_in,
            }
        }
    }

    impl Drop for Adapter {
        fn drop(&mut self) {
            let close = D3DKMT_CLOSEADAPTER {
                hAdapter: self.handle,
            };
            // SAFETY: The adapter was open until now and is closed once.
            let _ = unsafe { D3DKMTCloseAdapter(&close) };
        }
    }

    fn adapters() -> Vec<Adapter> {
        let mut found = [D3DKMT_ADAPTERINFO::default(); 32];
        let mut all = D3DKMT_ENUMADAPTERS2 {
            NumAdapters: found.len() as u32,
            pAdapters: found.as_mut_ptr(),
        };
        // SAFETY: The list has the length that is given with it.
        if unsafe { D3DKMTEnumAdapters2(&mut all) }.is_err() {
            return Vec::new();
        }
        let mut list: Vec<Adapter> = Vec::new();
        for info in &found[..(all.NumAdapters as usize).min(found.len())] {
            if let Some(a) = Adapter::open(info) {
                list.push(a)
            } else {
                let close = D3DKMT_CLOSEADAPTER {
                    hAdapter: info.hAdapter,
                };
                // SAFETY: Nothing kept this adapter, so it is closed here, once.
                let _ = unsafe { D3DKMTCloseAdapter(&close) };
            }
        }
        // Screens that only exist in software draw nothing themselves.
        list.retain(|a| a.engines > 0 && (a.total > 0 || !a.name.contains("Virtual")));
        list
    }

    impl Source {
        pub fn open() -> Self {
            Self {
                list: adapters(),
                looked: Instant::now(),
            }
        }

        pub fn read(&mut self, wanted: impl Fn(&str) -> bool) -> Vec<Card> {
            // A new driver or an external card changes the list.
            if self.looked.elapsed().as_secs() > 300 {
                let mut new = adapters();
                for a in &mut new {
                    if let Some(old) = self.list.iter().find(|o| o.luid == a.luid) {
                        a.worked = old.worked.clone();
                        a.at = old.at
                    }
                }
                self.list = new;
                self.looked = Instant::now()
            }
            let list = self.list.iter_mut().filter(|a| wanted(&a.name));
            list.map(Adapter::read).collect()
        }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::Card;
    use crate::t;
    use std::{
        fs,
        path::{Path, PathBuf},
        time::Instant,
    };

    struct Adapter {
        card: PathBuf,
        name: String,
        sensors: Option<PathBuf>,
        rest: Option<(f32, Instant)>,
        amd: bool,
    }

    pub struct Source(Vec<Adapter>);

    fn text(path: impl AsRef<Path>) -> Option<String> {
        Some(fs::read_to_string(path).ok()?.trim().to_owned())
    }

    fn number(path: impl AsRef<Path>) -> Option<f32> {
        text(path)?.parse().ok()
    }

    /// The name of a card in the list that comes with most systems.
    fn listed(all: &str, vendor: &str, device: &str) -> Option<String> {
        let mut lines = all
            .lines()
            .skip_while(|l| !l.starts_with(vendor))
            .skip(1)
            .take_while(|l| l.starts_with(['\t', '#']));
        let line = lines.find_map(|l| l.strip_prefix('\t')?.strip_prefix(device))?;
        let line = line.trim();
        // "Navi 21 [Radeon RX 6800/6800 XT]" has the known name at its end.
        let name = line
            .rsplit_once('[')
            .and_then(|(_, n)| n.strip_suffix(']'))
            .unwrap_or(line);
        Some(name.into())
    }

    fn adapters(root: &Path) -> Vec<Adapter> {
        let mut list = Vec::new();
        for entry in fs::read_dir(root).into_iter().flatten().flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            let numbered = file.strip_prefix("card").is_some_and(|n| {
                // The others, such as card0-DP-1, are its sockets.
                !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
            });
            if !numbered {
                continue;
            }
            let card = entry.path();
            let id = |name: &str| {
                let id = text(card.join("device").join(name))?;
                Some(id.trim_start_matches("0x").to_owned())
            };
            let (Some(vendor), Some(device)) = (id("vendor"), id("device")) else {
                continue;
            };
            let maker = match vendor.as_str() {
                "1002" => "AMD",
                "8086" => "Intel",
                "10de" => "NVIDIA",
                _ => continue,
            };
            let known = ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids"]
                .iter()
                .find_map(|p| listed(&fs::read_to_string(p).ok()?, &vendor, &device));
            let name = known.unwrap_or_else(|| t!("sensors-graphics").into());
            list.push(Adapter {
                name: if name.contains(maker) {
                    name
                } else {
                    format!("{maker} {name}")
                },
                sensors: fs::read_dir(card.join("device/hwmon"))
                    .ok()
                    .and_then(|mut d| d.next()?.ok())
                    .map(|d| d.path()),
                amd: vendor == "1002",
                rest: None,
                card,
            })
        }
        list.sort_by(|a, b| a.card.cmp(&b.card));
        list
    }

    impl Adapter {
        /// Intel only tells how long the card has slept.
        fn awake(&mut self) -> Option<f32> {
            let slept = [
                "gt/gt0/rc6_residency_ms",
                "device/tile0/gt0/gtidle/idle_residency_ms",
            ]
            .iter()
            .find_map(|p| number(self.card.join(p)))?;
            let now = Instant::now();
            let (before, at) = self.rest.replace((slept, now))?;
            let passed = (now - at).as_secs_f32() * 1000.;
            (passed > 100.).then(|| (100. * (1. - (slept - before) / passed)).clamp(0., 100.))
        }

        fn read(&mut self) -> Card {
            let device = self.card.join("device");
            let busy = number(device.join("gpu_busy_percent"));
            let load = busy.or_else(|| self.awake());
            let sensor = |name: &str| number(self.sensors.as_ref()?.join(name));
            let bytes = |name: &str| text(device.join(name))?.parse::<u64>().ok();
            let memory = bytes("mem_info_vram_used").zip(bytes("mem_info_vram_total"));
            let watts = sensor("power1_average").or_else(|| sensor("power1_input"));
            Card {
                name: self.name.clone(),
                temperature: sensor("temp1_input").map(|t| t / 1000.),
                load,
                memory,
                watts: watts.map(|w| w / 1e6),
                fan: sensor("fan1_input"),
                clock: sensor("freq1_input").map(|f| f / 1e6),
                built_in: if self.amd {
                    memory.is_none_or(|m| m.1 < 3 << 30)
                } else {
                    sensor("fan1_input").is_none()
                },
            }
        }
    }

    impl Source {
        pub fn open() -> Self {
            Self(adapters(Path::new("/sys/class/drm")))
        }

        pub fn read(&mut self, wanted: impl Fn(&str) -> bool) -> Vec<Card> {
            let list = self.0.iter_mut().filter(|a| wanted(&a.name));
            list.map(Adapter::read).collect()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_the_files_of_amd_and_intel() {
            let root = std::env::temp_dir().join(format!("margo-cards-{}", std::process::id()));
            let put = |name: &str, value: &str| {
                let path = root.join(name);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, format!("{value}\n")).unwrap()
            };
            put("card1/device/vendor", "0x1002");
            put("card1/device/device", "0xffff");
            put("card1/device/gpu_busy_percent", "37");
            put("card1/device/mem_info_vram_used", "2147483648");
            put("card1/device/mem_info_vram_total", "17179869184");
            put("card1/device/hwmon/hwmon3/temp1_input", "51000");
            put("card1/device/hwmon/hwmon3/power1_average", "84000000");
            put("card1-DP-1/device/vendor", "0x1002");
            put("card0/device/vendor", "0x8086");
            put("card0/device/device", "0xfffe");
            put("card0/gt/gt0/rc6_residency_ms", "1000");
            let mut all = adapters(&root);
            assert_eq!(all.len(), 2);
            let first: Vec<_> = all.iter_mut().map(Adapter::read).collect();
            assert!(first[0].load.is_none() && first[0].built_in);
            assert_eq!(first[1].temperature, Some(51.));
            assert_eq!((first[1].load, first[1].watts), (Some(37.), Some(84.)));
            assert!(!first[1].built_in && first[1].name.starts_with("AMD"));
            // It slept for a fourth of the time.
            std::thread::sleep(std::time::Duration::from_millis(200));
            put("card0/gt/gt0/rc6_residency_ms", "1050");
            let load = all[0].read().load.unwrap();
            assert!((60. ..=95.).contains(&load), "{load}");
            let _ = fs::remove_dir_all(&root);
        }

        #[test]
        fn names_from_the_list() {
            let all = "# c\n1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t73bf  Navi 21 [Radeon RX 6800]\n\t\t1002 0001  Other\n8086  Intel\n\t56a0  DG2 [Arc A770]\n\t9999  Plain\n";
            assert_eq!(listed(all, "1002", "73bf").unwrap(), "Radeon RX 6800");
            assert_eq!(listed(all, "8086", "56a0").unwrap(), "Arc A770");
            assert_eq!(listed(all, "8086", "9999").unwrap(), "Plain");
            assert_eq!(listed(all, "1002", "56a0"), None);
        }
    }
}

#[cfg(target_os = "macos")]
pub mod system {
    use super::Card;

    pub struct Source;

    impl Source {
        pub fn open() -> Self {
            Self
        }

        pub fn read(&mut self, wanted: impl Fn(&str) -> bool) -> Vec<Card> {
            let args = ["-r", "-d", "1", "-w", "0", "-c", "IOAccelerator"];
            let text = crate::telemetry::run("/usr/sbin/ioreg", &args).unwrap_or_default();
            let mut cards = super::accelerators(&text);
            cards.retain(|c| wanted(&c.name));
            cards
        }
    }
}

/// The answer of `ioreg` about the graphics of a Mac.
#[cfg(any(target_os = "macos", test))]
pub fn accelerators(text: &str) -> Vec<Card> {
    let mut list = Vec::new();
    for part in text.split("+-o ").skip(1) {
        let value = |name: &str| -> Option<f32> {
            let at = part.find(&format!("\"{name}\"="))? + name.len() + 3;
            let end = part[at..].find([',', '}', '\n'])?;
            part[at..at + end].trim().parse().ok()
        };
        let model = part
            .lines()
            .find_map(|l| l.split_once("\"model\" = "))
            .map(|(_, v)| v.trim_matches(['<', '>', '"', ' ']).to_owned());
        let Some(load) = value("Device Utilization %").or_else(|| value("GPU Activity(%)")) else {
            continue;
        };
        list.push(Card {
            built_in: !model.as_deref().unwrap_or_default().contains("Radeon"),
            name: model.unwrap_or_else(|| "Graphics".into()),
            temperature: value("Temperature(C)").filter(|t| *t > 0.),
            load: Some(load.clamp(0., 100.)),
            watts: value("Total Power(W)"),
            fan: value("Fan Speed(RPM)"),
            clock: value("Core Clock(MHz)"),
            memory: None,
        })
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_card_comes_first() {
        let card = |name: &str, built_in: bool| Card {
            name: name.into(),
            load: Some(20.),
            temperature: (!built_in).then_some(60.),
            memory: Some((1 << 30, 8 << 30)),
            built_in,
            ..Default::default()
        };
        let cards = vec![card("Intel UHD", true), card("AMD Radeon", false)];
        let all = sensors(cards.clone(), true);
        assert_eq!(all[0].key, "gpu-temp");
        assert_eq!(all[0].name, "AMD Radeon · Temperature");
        assert_eq!(all[2].value, Some(1024.));
        assert_eq!(all[2].max, 8192.);
        assert_eq!(all.iter().filter(|s| s.key == "gpu-load").count(), 1);
        // Next to a card of NVIDIA, they keep keys of their own.
        let all = sensors(cards, false);
        assert!(all.iter().all(|s| s.key.starts_with("gpu:")));
        // Two of the same are told apart.
        let twins = sensors(vec![card("A", false), card("A", false)], false);
        assert_ne!(twins[0].key, twins[twins.len() / 2].key);
    }

    #[test]
    fn graphics_of_a_mac() {
        let text = "+-o AGXAcceleratorG13X  <class AGXAcceleratorG13X, id 0x1>\n    {\n      \"model\" = \"Apple M1 Pro\"\n      \"PerformanceStatistics\" = {\"In use system memory\"=1,\"Device Utilization %\"=12,\"Renderer Utilization %\"=11}\n    }\n";
        let all = accelerators(text);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "Apple M1 Pro");
        assert_eq!((all[0].load, all[0].built_in), (Some(12.), true));
        assert!(accelerators("").is_empty());
    }

    #[test]
    #[ignore = "Uses local hardware"]
    fn inspect_cards() {
        let mut reader = Reader::open();
        reader.read();
        std::thread::sleep(std::time::Duration::from_secs(2));
        let mut system = system::Source::open();
        system.read(|_| true);
        let start = std::time::Instant::now();
        println!("{:#?}", system.read(|_| true));
        println!("one look takes {:?}", start.elapsed());
        for s in reader.read() {
            println!("{}  {}  {:?} {}", s.key, s.name, s.value, s.unit)
        }
    }
}
