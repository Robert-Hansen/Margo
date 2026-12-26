//! How much each process uses the graphics card. On Linux the drivers of AMD and Intel tell it
//! beside every open file, and NVIDIA through its own tool. macOS notes it with each program
//! that draws.
use std::collections::HashMap;
#[cfg(target_os = "linux")]
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

/// The work of one engine so far, in nanoseconds or in steps out of all steps.
pub type Work = (f64, Option<f64>);

/// One program's line to a graphics card.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Client {
    pub card: String,
    pub id: String,
    pub engines: HashMap<String, Work>,
}

#[cfg(any(target_os = "linux", test))]
pub fn client(text: &str) -> Option<Client> {
    let mut found = Client::default();
    for line in text.lines() {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        let number = || value.split(' ').next()?.parse::<f64>().ok();
        match name {
            "drm-pdev" => found.card = value.into(),
            "drm-client-id" => found.id = value.into(),
            _ => {
                if name.starts_with("drm-engine-capacity-") {
                } else if let Some(engine) = name.strip_prefix("drm-engine-") {
                    found.engines.entry(engine.into()).or_default().0 = number()?
                } else if let Some(engine) = name.strip_prefix("drm-total-cycles-") {
                    found.engines.entry(engine.into()).or_default().1 = number()
                } else if let Some(engine) = name.strip_prefix("drm-cycles-") {
                    found.engines.entry(engine.into()).or_default().0 = number()?
                }
            }
        }
    }
    (!found.id.is_empty() && !found.engines.is_empty()).then_some(found)
}

/// Percent of the busiest engine between two looks.
pub fn load(old: &Client, new: &Client, seconds: f64) -> f32 {
    let share = |(name, (now, all)): (&String, &Work)| {
        let (before, before_all) = *old.engines.get(name)?;
        let room = match (all, before_all) {
            (Some(a), Some(b)) => a - b,
            _ => seconds * 1e9,
        };
        (room > 0.).then(|| ((now - before) / room * 100.).clamp(0., 100.) as f32)
    };
    new.engines.iter().filter_map(share).fold(0., f32::max)
}

/// `# gpu  pid  type  sm  mem …`, then one line for each process.
#[cfg(any(target_os = "linux", test))]
#[derive(Default)]
pub struct Table {
    pub process: usize,
    pub load: usize,
}

#[cfg(any(target_os = "linux", test))]
impl Table {
    pub fn line(&mut self, line: &str) -> Option<(u32, f32)> {
        if let Some(head) = line.trim().strip_prefix('#') {
            let place = |name: &str| head.split_whitespace().position(|w| w == name);
            if let (Some(process), Some(load)) = (place("pid"), place("sm")) {
                *self = Self { process, load }
            }
            return None;
        }
        let words: Vec<_> = line.split_whitespace().collect();
        let process = words.get(self.process)?.parse().ok()?;
        // A dash means that it did nothing.
        let load = words.get(self.load)?.parse().unwrap_or(0.);
        (self.load > 0).then_some((process, load))
    }
}

#[cfg(target_os = "linux")]
pub type Loads = Arc<Mutex<HashMap<u32, (Instant, f32)>>>;
/// The tool of NVIDIA, which says something every two seconds until this is dropped.
#[cfg(target_os = "linux")]
pub struct Tool(pub std::process::Child, Loads);

#[cfg(target_os = "linux")]
impl Tool {
    pub fn start() -> Option<Self> {
        use std::{io::BufRead, process::*};

        if !crate::platform::has("nvidia-smi") {
            return None;
        }
        let mut child = Command::new("nvidia-smi")
            .args(["pmon", "-s", "u", "-d", "2"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let out = std::io::BufReader::new(child.stdout.take()?);
        let loads = Loads::default();
        let to = loads.clone();
        std::thread::spawn(move || {
            let mut table = Table::default();
            for line in out.lines().map_while(Result::ok) {
                if let Some((process, load)) = table.line(&line) {
                    to.lock().unwrap().insert(process, (Instant::now(), load));
                }
            }
        });
        Some(Self(child, loads))
    }
}

#[cfg(target_os = "linux")]
impl Drop for Tool {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What `ioreg` prints about the programs that draw: the process, and nanoseconds so far.
#[cfg(any(target_os = "macos", test))]
pub fn drawn(text: &str) -> Vec<(u32, f64)> {
    let mut found: Vec<(u32, f64)> = Vec::new();
    let (mut process, mut time) = (None, None);
    for line in text.lines().chain(["+-o end"]) {
        if line.contains("+-o ") {
            if let (Some(p), Some(t)) = (process.take(), time.take()) {
                match found.iter_mut().find(|f| f.0 == p) {
                    Some(f) => f.1 += t,
                    None => found.push((p, t)),
                }
            }
            (process, time) = (None, None)
        } else if let Some((_, rest)) = line.split_once("\"IOUserClientCreator\" = \"pid ") {
            process = rest.split(',').next().and_then(|n| n.parse().ok())
        } else if line.contains("\"AppUsage\"") {
            let parts = line.split("\"accumulatedGPUTime\"=").skip(1);
            let number = |p: &str| {
                let end = p.find(|c: char| !c.is_ascii_digit()).unwrap_or(p.len());
                p[..end].parse::<f64>().ok()
            };
            time = Some(parts.filter_map(number).sum())
        }
    }
    found
}

#[derive(Default)]
pub struct Cards {
    pub old: HashMap<(String, String), Client>,
    #[cfg(target_os = "linux")]
    pub tool: Option<Tool>,
    /// Whether any driver said anything.
    pub known: bool,
}

impl Cards {
    pub fn open() -> Self {
        Self {
            #[cfg(target_os = "linux")]
            tool: Tool::start(),
            ..Default::default()
        }
    }

    /// Percent of the graphics card for each of these processes that uses it.
    pub fn next(
        &mut self,
        processes: impl Iterator<Item = u32>,
        seconds: f32,
    ) -> HashMap<u32, f32> {
        let mut now = HashMap::new();
        let mut loads: HashMap<u32, f32> = HashMap::new();
        for (process, c) in Self::clients(processes) {
            let key = (c.card.clone(), c.id.clone());
            // Two files of one program can lead to the same line.
            if now.contains_key(&key) {
                continue;
            }
            if let Some(old) = self.old.get(&key) {
                *loads.entry(process).or_default() += load(old, &c, seconds.into())
            }
            now.insert(key, c);
        }
        self.known |= !now.is_empty();
        self.old = now;
        #[cfg(target_os = "linux")]
        if let Some(Tool(_, told)) = &self.tool {
            let mut told = told.lock().unwrap();
            told.retain(|_, v| v.0.elapsed() < Duration::from_secs(5));
            self.known |= !told.is_empty();
            for (process, (_, load)) in told.iter() {
                *loads.entry(*process).or_default() += load
            }
        }
        loads
    }

    #[cfg(target_os = "linux")]
    pub fn clients(processes: impl Iterator<Item = u32>) -> Vec<(u32, Client)> {
        let mut found = Vec::new();
        for process in processes {
            let Ok(files) = std::fs::read_dir(format!("/proc/{process}/fd")) else {
                continue;
            };
            for file in files.flatten() {
                // Only files that lead to a graphics card are worth reading.
                if !std::fs::read_link(file.path()).is_ok_and(|to| to.starts_with("/dev/dri")) {
                    continue;
                }
                let name = file.file_name();
                let about = format!("/proc/{process}/fdinfo/{}", name.to_string_lossy());
                let text = std::fs::read_to_string(about).unwrap_or_default();
                found.extend(client(&text).map(|c| (process, c)))
            }
        }
        found
    }

    #[cfg(target_os = "macos")]
    pub fn clients(_: impl Iterator<Item = u32>) -> Vec<(u32, Client)> {
        let text =
            crate::platform::output("ioreg", &["-r", "-k", "AppUsage", "-d", "1", "-w", "0"]);
        let one = |(process, time): (u32, f64)| {
            let client = Client {
                id: process.to_string(),
                engines: [(String::new(), (time, None))].into(),
                ..Default::default()
            };
            (process, client)
        };
        drawn(&text).into_iter().map(one).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_of_amd_and_intel() {
        let text = |gfx: u64, video: u64| {
            format!(
                "pos:\t0\nflags:\t02\ndrm-driver:\tamdgpu\ndrm-client-id:\t42\n\
                 drm-pdev:\t0000:03:00.0\ndrm-engine-capacity-video:\t2\n\
                 drm-memory-vram:\t100 KiB\ndrm-engine-gfx:\t{gfx} ns\ndrm-engine-dec:\t{video} ns\n"
            )
        };
        let (a, b) = (client(&text(0, 0)), client(&text(1_000_000_000, 5)));
        assert_eq!(load(&a.unwrap(), &b.unwrap(), 2.), 50.);
        // The newer driver of Intel counts steps.
        let text = |used: u64, all: u64| {
            format!("drm-client-id: 7\ndrm-cycles-rcs: {used}\ndrm-total-cycles-rcs: {all}\n")
        };
        let (a, b) = (client(&text(100, 1000)), client(&text(350, 2000)));
        assert_eq!(load(&a.unwrap(), &b.unwrap(), 9.), 25.);
        assert_eq!(client("pos:\t0\nflags:\t02\n"), None);
    }

    #[test]
    fn table_of_nvidia() {
        let mut t = Table::default();
        let text = "# gpu         pid   type     sm    mem    enc    dec    command\n\
                    # Idx           #    C/G      %      %      %      %    name\n\
                    \u{20}   0       2210     G     12      3      -      -    Xorg\n\
                    \u{20}   0       3000     C      -      -      -      -    blender\n\
                    \u{20}   0          -     -      -      -      -      -    -\n";
        let all: Vec<_> = text.lines().filter_map(|l| t.line(l)).collect();
        assert_eq!(all, [(2210, 12.), (3000, 0.)]);
    }

    #[test]
    fn notes_of_macos() {
        let text = include_str!("../../../../fixtures/ioreg.txt");
        assert_eq!(drawn(text), [(604, 200.)]);
    }
}
