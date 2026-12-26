//! Open apps on Linux and macOS. Linux knows them by their desktop entries, macOS by their
//! bundles. The X server adds the windows of each app and whether they answer.
pub mod cards;

use super::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, UpdateKind};

/// What makes a process an app.
#[derive(Clone, PartialEq, Debug)]
pub struct Program {
    pub key: String,
    pub name: String,
    pub picture: Option<PathBuf>,
    pub place: PathBuf,
    /// It lives outside the folders for apps, like a small tool in the menu bar.
    pub helper: bool,
}

/// Where the apps are that were seen, to bring them to the front.
pub static PLACES: Mutex<Vec<(String, PathBuf, String)>> = Mutex::new(Vec::new());

#[derive(Default)]
pub struct Source {
    pub sys: sysinfo::System,
    pub at: Option<Instant>,
    pub finder: Finder,
    /// The app of each process, by its number and start.
    pub who: HashMap<(Pid, u64), Option<Program>>,
    pub colors: HashMap<String, usize>,
    pub old: HashMap<String, App>,
    pub cards: cards::Cards,
    #[cfg(target_os = "linux")]
    pub asker: Option<crate::x11::Asker>,
}

/// Whether any driver tells how each process uses the graphics card.
pub static GRAPHICS: AtomicBool = AtomicBool::new(false);

impl Source {
    pub fn open() -> Self {
        Self {
            finder: Finder::open(),
            cards: cards::Cards::open(),
            #[cfg(target_os = "linux")]
            asker: crate::x11::here().then(crate::x11::Asker::open),
            ..Default::default()
        }
    }

    pub fn next(&mut self) -> Option<Look> {
        let now = Instant::now();
        let passed = self.at.replace(now).map(|t| now - t);
        let what = ProcessRefreshKind::nothing()
            .without_tasks()
            .with_cpu()
            .with_memory()
            .with_disk_usage()
            .with_exe(UpdateKind::OnlyIfNotSet);
        self.sys
            .refresh_processes_specifics(ProcessesToUpdate::All, true, what);
        self.sys.refresh_memory();
        let seconds = passed?.as_secs_f32().max(0.01);
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
        let all = self.sys.processes();
        let finder = &self.finder;
        self.who
            .retain(|(id, start), _| all.get(id).is_some_and(|p| p.start_time() == *start));
        for (id, p) in all {
            self.who
                .entry((*id, p.start_time()))
                .or_insert_with(|| finder.program(id.as_u32(), p.exe()));
        }
        // A process that is no app itself belongs to the app that started it.
        let program = |id: Pid| -> Option<&Program> {
            let mut at = id;
            for _ in 0..16 {
                let p = all.get(&at)?;
                if let Some(Some(found)) = self.who.get(&(at, p.start_time())) {
                    return Some(found);
                }
                at = p.parent()?;
            }
            None
        };
        let mut groups: HashMap<&str, (&Program, Vec<Pid>)> = HashMap::new();
        let mut look = Look {
            room: gigabytes(self.sys.total_memory()),
            ..Default::default()
        };
        look.all[MEMORY] = gigabytes(self.sys.used_memory());
        for (id, p) in all {
            look.all[CPU] += p.cpu_usage() / cores;
            look.all[DISK] += moved(p) / seconds;
            if let Some(app) = program(*id) {
                groups
                    .entry(&app.key)
                    .or_insert_with(|| (app, Vec::new()))
                    .1
                    .push(*id)
            }
        }
        look.all[CPU] = look.all[CPU].min(100.);
        let shown = groups.values().flat_map(|g| &g.1).map(|id| id.as_u32());
        let loads = self.cards.next(shown, seconds);
        GRAPHICS.store(self.cards.known, Ordering::Relaxed);
        look.all[GPU] = loads.values().sum::<f32>().min(100.);
        let gentle = GENTLE.lock().unwrap().clone();
        #[cfg(target_os = "linux")]
        let panes = crate::x11::panes();
        #[cfg(target_os = "linux")]
        let silent = {
            let all: Vec<_> = panes.iter().map(|p| p.window).collect();
            self.asker.as_mut().map(|a| a.silent(&all))
        }
        .unwrap_or_default();
        let mine = std::process::id();
        for (key, (app, members)) in groups {
            let mut uses = Use::default();
            for p in members.iter().filter_map(|id| all.get(id)) {
                uses[CPU] += p.cpu_usage() / cores;
                uses[MEMORY] += gigabytes(own_memory(p));
                uses[DISK] += moved(p) / seconds;
                uses[GPU] += loads.get(&p.pid().as_u32()).copied().unwrap_or(0.);
            }
            uses[GPU] = uses[GPU].min(100.);
            let old = self.old.get(key);
            if app.helper && old.is_none() && uses[MEMORY] < 0.25 && uses[CPU] < 3. {
                continue;
            }
            // The processes that started the others of this app.
            let ids: Vec<_> = members
                .iter()
                .filter_map(|id| all.get(id))
                .filter(|p| p.parent().is_none_or(|up| !members.contains(&up)))
                .map(|p| (p.pid().as_u32(), p.start_time() as i64))
                .collect();
            // An app that started again has new processes, with full power.
            let less = ids.iter().any(|id| gentle.contains(id));
            let colors = &mut self.colors;
            let color = if let Some(c) = colors.get(key) {
                *c
            } else {
                let c = free_color(colors.values().copied());
                colors.insert(key.into(), c);
                c
            };
            let mut places = PLACES.lock().unwrap();
            if !places.iter().any(|p| p.0 == key) {
                places.push((key.into(), app.place.clone(), app.name.clone()))
            }
            let state = if app.helper {
                State::Background
            } else {
                State::Running
            };
            #[cfg(target_os = "linux")]
            let (state, windows) = {
                note_unit(key, members[0].as_u32());
                let own = |p: &&crate::x11::Pane| members.contains(&Pid::from_u32(p.process));
                let list: Vec<_> = panes.iter().filter(own).collect();
                let state = if list.iter().any(|p| silent.contains(&p.window)) {
                    State::Hung
                } else if !list.is_empty() && list.iter().all(|p| p.hidden) {
                    State::Minimized
                } else {
                    state
                };
                (state, list.iter().map(|p| p.window as isize).collect())
            };
            #[cfg(target_os = "macos")]
            let windows = Vec::new();
            let first = members.iter().filter_map(|id| all.get(id));
            let (past, calm) = follow(old, uses);
            look.apps.push(App {
                key: key.into(),
                name: app.name.clone(),
                icon: None,
                picture: app.picture.clone(),
                color,
                state,
                hung: (state == State::Hung).then(|| {
                    let since = old.and_then(|o| o.hung);
                    since.unwrap_or_else(Instant::now)
                }),
                open: first.map(|p| p.run_time()).max().unwrap_or(0),
                uses,
                calm,
                past,
                ids,
                windows,
                mine: members.iter().any(|id| id.as_u32() == mine),
                gentle: less,
            });
        }
        look.finish();
        self.old = look
            .apps
            .iter()
            .map(|a| (a.key.clone(), a.clone()))
            .collect();
        Some(look)
    }
}

pub fn gigabytes(bytes: u64) -> f32 {
    bytes as f32 / (1u64 << 30) as f32
}

/// MB read and written since the last look.
pub fn moved(p: &sysinfo::Process) -> f32 {
    let u = p.disk_usage();
    (u.read_bytes + u.written_bytes) as f32 / 1e6
}

/// Memory that no other process shares, as far as the system tells.
pub fn own_memory(p: &sysinfo::Process) -> u64 {
    #[cfg(target_os = "linux")]
    if let Some(own) = std::fs::read_to_string(format!("/proc/{}/status", p.pid()))
        .ok()
        .and_then(|text| anonymous(&text))
    {
        return own;
    }
    p.memory()
}

#[cfg(target_os = "linux")]
pub fn anonymous(status: &str) -> Option<u64> {
    let line = status.lines().find_map(|l| l.strip_prefix("RssAnon:"))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kilobytes * 1024)
}

/// The processes of the app that are still the same ones.
pub fn alive(app: &App) -> Vec<String> {
    let mut sys = sysinfo::System::new();
    let ids: Vec<_> = app.ids.iter().map(|i| Pid::from_u32(i.0)).collect();
    let what = ProcessRefreshKind::nothing().without_tasks();
    sys.refresh_processes_specifics(ProcessesToUpdate::Some(&ids), true, what);
    app.ids
        .iter()
        .filter(|(id, start)| {
            sys.process(Pid::from_u32(*id))
                .is_some_and(|p| p.start_time() as i64 == *start)
        })
        .map(|i| i.0.to_string())
        .collect()
}

pub fn start(program: &str, args: &[String]) -> bool {
    match std::process::Command::new(program).args(args).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
            true
        }
        Err(_) => false,
    }
}

pub fn place(app: &App) -> Option<(PathBuf, String)> {
    let places = PLACES.lock().unwrap();
    let found = places.iter().find(|p| p.0 == app.key)?;
    Some((found.1.clone(), found.2.clone()))
}

pub fn fronts(app: &App) -> bool {
    cfg!(target_os = "macos") || !app.windows.is_empty()
}

pub fn hangs() -> bool {
    #[cfg(target_os = "linux")]
    return crate::x11::here();
    #[cfg(target_os = "macos")]
    false
}

pub fn graphics() -> bool {
    GRAPHICS.load(Ordering::Relaxed)
}

/// macOS brings an app that is open to the front. On Linux the desktop does it, for windows
/// that the X server knows.
pub fn front(app: &App) -> bool {
    match place(app) {
        Some((path, _)) if cfg!(target_os = "macos") => {
            start("open", &["-a".into(), path.display().to_string()])
        }
        #[cfg(target_os = "linux")]
        _ => app
            .windows
            .last()
            .is_some_and(|w| crate::x11::raise(*w as u32)),
        #[cfg(target_os = "macos")]
        _ => false,
    }
}

/// Asks the app to quit.
pub fn close(app: &App) -> bool {
    if app.mine {
        return false;
    }
    if cfg!(target_os = "macos") {
        let Some((_, name)) = place(app) else {
            return false;
        };
        let name = name.replace('\\', "\\\\").replace('"', "\\\"");
        return start("osascript", &["-e".into(), format!("quit app \"{name}\"")]);
    }
    let mut args = vec!["-TERM".to_string()];
    args.extend(alive(app));
    args.len() > 1 && start("kill", &args)
}

/// The group of each app that systemd can give less of the processor.
#[cfg(target_os = "linux")]
pub static UNITS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

#[cfg(target_os = "linux")]
pub fn note_unit(key: &str, process: u32) {
    let mut all = UNITS.lock().unwrap();
    if all.iter().any(|u| u.0 == key) {
        return;
    }
    let text = std::fs::read_to_string(format!("/proc/{process}/cgroup")).unwrap_or_default();
    // An empty name notes that there is none.
    let name = text.lines().last().and_then(|path| {
        let (above, unit) = unit(path)?;
        let given = format!("/sys/fs/cgroup{above}/cgroup.controllers");
        let given = std::fs::read_to_string(given).ok()?;
        given.split_whitespace().any(|c| c == "cpu").then_some(unit)
    });
    all.push((key.into(), name.unwrap_or_default()))
}

/// The place of the user's systemd and the group of one app in it. Programs that were started
/// in a terminal share its group and are left alone.
#[cfg(target_os = "linux")]
pub fn unit(path: &str) -> Option<(String, String)> {
    let path = path.trim().strip_prefix("0::")?;
    let end = path.find("/user@")? + 1;
    let end = end + path[end..].find('/')?;
    let unit = path.rsplit('/').next()?;
    let own = unit.starts_with("app-") || unit.starts_with("snap.");
    own.then(|| (path[..end].to_owned(), unit.to_owned()))
}

pub fn gentles(app: &App) -> bool {
    #[cfg(target_os = "macos")]
    return !app.ids.is_empty();
    #[cfg(target_os = "linux")]
    {
        let all = UNITS.lock().unwrap();
        all.iter().any(|u| u.0 == app.key && !u.1.is_empty())
    }
}

/// Lets other apps go first, or stops doing so.
pub fn gentle(app: &App, on: bool) -> bool {
    let run = |program: &str, args: &[&str]| {
        let done = std::process::Command::new(program).args(args).output();
        done.is_ok_and(|o| o.status.success())
    };
    #[cfg(target_os = "macos")]
    let done = {
        let all = alive(app);
        // The way of macOS for work in the background: the slow cores, and last in every row.
        let one = |id: &String| run("taskpolicy", &[if on { "-b" } else { "-B" }, "-p", id]);
        !all.is_empty() && all.iter().all(one)
    };
    #[cfg(target_os = "linux")]
    let done = {
        let all = UNITS.lock().unwrap();
        let unit = all.iter().find(|u| u.0 == app.key).map(|u| u.1.clone());
        drop(all);
        let weight = if on { "CPUWeight=10" } else { "CPUWeight=100" };
        unit.is_some_and(|u| {
            let args = ["--user", "set-property", "--runtime", &u, weight];
            !u.is_empty() && run("systemctl", &args)
        })
    };
    if done {
        let mut all = GENTLE.lock().unwrap();
        all.retain(|id| !app.ids.contains(id));
        if on {
            all.extend(&app.ids)
        }
    }
    done
}

#[cfg(target_os = "macos")]
#[derive(Default)]
pub struct Finder;

#[cfg(target_os = "macos")]
impl Finder {
    pub fn open() -> Self {
        Self
    }

    pub fn program(&self, _: u32, exe: Option<&Path>) -> Option<Program> {
        let place = bundle(exe?)?;
        let name = place.file_stem()?.to_string_lossy().into_owned();
        let home = std::env::var("HOME").unwrap_or_default();
        let folder = place.parent()?;
        let finder = place == Path::new("/System/Library/CoreServices/Finder.app");
        // What macOS itself runs is no app, except the Finder and those among the apps.
        if place.starts_with("/System/Library") && !finder {
            return None;
        }
        let known = [
            Path::new("/Applications"),
            Path::new("/System/Applications"),
        ];
        let own = Path::new(&home).join("Applications");
        let among = known.iter().any(|k| folder.starts_with(k)) || folder.starts_with(own);
        Some(Program {
            key: format!("{name}.app"),
            picture: picture(&place, &name),
            name,
            place,
            helper: !among && !finder,
        })
    }
}

/// The outermost bundle around a program, so that helpers count for their app.
#[cfg(any(target_os = "macos", test))]
pub fn bundle(exe: &Path) -> Option<PathBuf> {
    let mut place = PathBuf::new();
    for part in exe.components() {
        place.push(part);
        if Path::new(&part).extension().is_some_and(|e| e == "app") {
            return Some(place);
        }
    }
    None
}

#[cfg(any(target_os = "macos", test))]
pub fn image_in(data: &[u8]) -> Option<&[u8]> {
    // A list of images: a name of four letters, the size with this head, then the image.
    let mut at = 8;
    let mut best: Option<&[u8]> = None;
    while let Some(head) = data.get(at..at + 8) {
        let size = u32::from_be_bytes(head[4..8].try_into().unwrap()) as usize;
        let image = data.get(at + 8..at.checked_add(size)?)?;
        // The smallest one that stays sharp on the display.
        let wanted = [b"ic07", b"ic08", b"ic13", b"ic12"]
            .iter()
            .any(|k| head[..4] == k[..]);
        if wanted && image.starts_with(b"\x89PNG") && best.is_none_or(|b| image.len() < b.len()) {
            best = Some(image)
        }
        at += size.max(8);
    }
    best
}

#[cfg(target_os = "macos")]
pub fn picture(place: &Path, name: &str) -> Option<PathBuf> {
    let folder = place.join("Contents/Resources");
    let mut icons: Vec<_> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "icns"))
        .collect();
    icons.sort_by_key(|p| {
        let stem = p.file_stem().unwrap_or_default().to_string_lossy();
        let stem = stem.to_lowercase();
        let first = [&name.to_lowercase(), "appicon", "app", "icon"]
            .iter()
            .position(|k| stem == *k);
        (first.unwrap_or(9), stem)
    });
    let data = std::fs::read(icons.first()?).ok()?;
    let folder = std::env::temp_dir().join("margo-icons");
    std::fs::create_dir_all(&folder).ok()?;
    let file = folder.join(format!("{name}.png"));
    std::fs::write(&file, image_in(&data)?).ok()?;
    Some(file)
}

/// One app in the menu of a Linux desktop.
#[cfg(target_os = "linux")]
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub icon: String,
    /// The program, and the folder it lives in with links followed.
    pub exec: String,
    pub folder: Option<PathBuf>,
}

#[cfg(target_os = "linux")]
#[derive(Default)]
pub struct Finder {
    pub folders: Vec<PathBuf>,
    pub entries: Vec<Entry>,
}

#[cfg(target_os = "linux")]
pub fn entry(id: &str, text: &str) -> Option<Entry> {
    let mut found = Entry {
        id: id.into(),
        ..Default::default()
    };
    let main = text
        .lines()
        .skip_while(|l| l.trim() != "[Desktop Entry]")
        .skip(1)
        .take_while(|l| !l.starts_with('['));
    for line in main {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Name" => found.name = value.into(),
            "Icon" => found.icon = value.into(),
            "Exec" => {
                // Skips a leading env with its settings.
                let program = value
                    .split_whitespace()
                    .map(|w| w.trim_matches('"'))
                    .find(|w| *w != "env" && !w.ends_with("/env") && !w.contains('='));
                found.exec = program.unwrap_or_default().into()
            }
            "NoDisplay" | "Hidden" | "Terminal" if value == "true" => return None,
            _ => {}
        }
    }
    (!found.name.is_empty() && !found.exec.is_empty()).then_some(found)
}

/// The name of an app in the group that the desktop started it in, like
/// `app-gnome-org.gnome.Nautilus-4242.scope` or `snap.firefox.firefox-1a2b.scope`.
#[cfg(target_os = "linux")]
pub fn group(path: &str) -> Option<Vec<String>> {
    let unit = path
        .trim()
        .rsplit('/')
        .find(|p| p.starts_with("app-") || p.starts_with("snap."))?;
    let unit = unit.replace("\\x2d", "\u{1}");
    let unit = unit
        .strip_suffix(".scope")
        .or_else(|| unit.strip_suffix(".service"))?;
    let real = |s: &str| s.replace('\u{1}', "-");
    if let Some(snap) = unit.strip_prefix("snap.") {
        let mut parts = snap.split(['.', '-']);
        let (a, b) = (parts.next()?, parts.next()?);
        return Some(vec![real(&format!("{a}_{b}"))]);
    }
    let unit = unit.strip_prefix("app-")?;
    let unit = unit.split('@').next()?;
    // A number at the end tells apart two starts of one app.
    let unit = match unit.rsplit_once('-') {
        Some((name, n)) if n.chars().all(|c| c.is_ascii_digit()) => name,
        _ => unit,
    };
    // The desktop may put its own name in front.
    let mut names = vec![real(unit)];
    if let Some((_, rest)) = unit.split_once('-') {
        names.push(real(rest))
    }
    Some(names)
}

#[cfg(target_os = "linux")]
impl Finder {
    pub fn open() -> Self {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
        let own = std::env::var_os("XDG_DATA_HOME")
            .map_or_else(|| home.join(".local/share"), PathBuf::from);
        let shared = std::env::var("XDG_DATA_DIRS")
            .ok()
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
        let mut folders = vec![own.clone(), own.join("flatpak/exports/share")];
        folders.extend(shared.split(':').map(PathBuf::from));
        folders.push("/var/lib/flatpak/exports/share".into());
        folders.push("/var/lib/snapd/desktop".into());
        folders.push("/usr/share".into());
        folders.dedup();
        let mut entries: Vec<Entry> = Vec::new();
        for folder in &folders {
            let Ok(files) = std::fs::read_dir(folder.join("applications")) else {
                continue;
            };
            for path in files.flatten().map(|f| f.path()) {
                let id = path.file_stem().unwrap_or_default().to_string_lossy();
                if path.extension().is_none_or(|e| e != "desktop")
                    || entries.iter().any(|e| *e.id == *id)
                {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                if let Some(mut e) = entry(&id, &text) {
                    e.folder = home_of(&e.exec);
                    entries.push(e)
                }
            }
        }
        Self { folders, entries }
    }

    pub fn program(&self, id: u32, exe: Option<&Path>) -> Option<Program> {
        let group = std::fs::read_to_string(format!("/proc/{id}/cgroup"))
            .ok()
            .and_then(|text| group(text.lines().last()?));
        let named = group.and_then(|names| {
            self.entries
                .iter()
                .find(|e| names.iter().any(|n| n.eq_ignore_ascii_case(&e.id)))
        });
        let e = named.or_else(|| self.by_file(exe?))?;
        Some(Program {
            key: e.id.clone(),
            name: e.name.clone(),
            picture: self.picture(&e.icon),
            place: PathBuf::from(&e.exec),
            helper: false,
        })
    }

    pub fn by_file(&self, exe: &Path) -> Option<&Entry> {
        let file = exe.file_name()?;
        let same = |e: &&Entry| Path::new(&e.exec).file_name() == Some(file);
        self.entries.iter().find(same).or_else(|| {
            let folder = exe.parent()?;
            self.entries
                .iter()
                .find(|e| e.folder.as_deref() == Some(folder))
        })
    }

    pub fn picture(&self, name: &str) -> Option<PathBuf> {
        if name.starts_with('/') {
            return Some(PathBuf::from(name)).filter(|p| p.exists());
        }
        let sizes = ["128x128", "256x256", "96x96", "64x64", "512x512", "48x48"];
        let icons = self.folders.iter().flat_map(|f| {
            sizes.map(|size| f.join(format!("icons/hicolor/{size}/apps/{name}.png")))
        });
        let loose = self
            .folders
            .iter()
            .map(|f| f.join(format!("pixmaps/{name}.png")));
        icons.chain(loose).find(|p| p.exists())
    }
}

/// The icons of installed apps, by their names.
#[cfg(target_os = "linux")]
pub fn installed(names: &[&str]) -> Vec<Icon> {
    let finder = Finder::open();
    let find = |name: &&str| {
        let entry = finder.entries.iter().find(|e| e.name == **name);
        (None, entry.and_then(|e| finder.picture(&e.icon)))
    };
    names.iter().map(find).collect()
}

#[cfg(target_os = "macos")]
pub fn installed(names: &[&str]) -> Vec<Icon> {
    let find = |name: &&str| {
        let place = Path::new("/Applications").join(format!("{name}.app"));
        (None, picture(&place, name))
    };
    names.iter().map(find).collect()
}

/// The folder of a program, if that folder belongs to the app alone.
#[cfg(target_os = "linux")]
pub fn home_of(exec: &str) -> Option<PathBuf> {
    let path = if exec.starts_with('/') {
        PathBuf::from(exec)
    } else {
        std::env::split_paths(&std::env::var_os("PATH")?)
            .map(|p| p.join(exec))
            .find(|p| p.exists())?
    };
    let folder = std::fs::canonicalize(path).ok()?.parent()?.to_path_buf();
    let shared = folder.ends_with("bin") || folder.ends_with("sbin") || folder.ends_with("games");
    (!shared).then_some(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_are_inside_the_bundle_of_their_app() {
        let exe = "/Applications/Music.app/Contents/Frameworks/Helper.app/Contents/MacOS/Helper";
        let app = Path::new("/Applications/Music.app");
        assert_eq!(bundle(Path::new(exe)).as_deref(), Some(app));
        assert_eq!(bundle(Path::new("/usr/bin/top")), None);
    }

    /// `systemd-run --user --unit=app-margotest@1.service sleep 60` first.
    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "needs a program started by systemd"]
    fn live_less_power() {
        let process = std::env::var("MARGO_PROCESS").unwrap().parse().unwrap();
        note_unit("test", process);
        let app = App {
            key: "test".into(),
            name: String::new(),
            icon: None,
            picture: None,
            color: 0,
            state: State::Running,
            hung: None,
            open: 0,
            uses: Default::default(),
            calm: Default::default(),
            past: Default::default(),
            ids: Vec::new(),
            windows: Vec::new(),
            mine: false,
            gentle: false,
        };
        assert!(gentles(&app));
        let weight = || {
            let group = std::fs::read_to_string(format!("/proc/{process}/cgroup")).unwrap();
            let path = group.trim().strip_prefix("0::").unwrap();
            std::fs::read_to_string(format!("/sys/fs/cgroup{path}/cpu.weight")).unwrap()
        };
        assert!(gentle(&app, true));
        assert_eq!(weight().trim(), "10");
        assert!(gentle(&app, false));
        assert_eq!(weight().trim(), "100");
    }

    #[test]
    fn icon_lists() {
        let mut data = b"icns\0\0\0\0".to_vec();
        for (name, image) in [(b"ic04", &b"ARGB"[..]), (b"ic07", b"\x89PNG small")] {
            data.extend(name);
            data.extend((image.len() as u32 + 8).to_be_bytes());
            data.extend(image);
        }
        assert_eq!(image_in(&data), Some(&b"\x89PNG small"[..]));
        // One that breaks off is no picture.
        assert_eq!(image_in(&data[..data.len() - 3]), None);
        assert_eq!(image_in(b"icns\0\0\0\0ic07\0\0\0\0"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn desktop_entries() {
        let text = "[Desktop Entry]\nName=Files\nName[da]=Filer\nIcon=files\n\
                    Exec=env A=1 /usr/bin/nautilus --new %U\n[Desktop Action x]\nName=Other\n";
        let e = entry("org.gnome.Nautilus", text).unwrap();
        assert_eq!(
            (e.name.as_str(), e.exec.as_str()),
            ("Files", "/usr/bin/nautilus")
        );
        assert_eq!(
            entry("a", "[Desktop Entry]\nName=A\nExec=a\nNoDisplay=true"),
            None
        );
        let first = |path: &str| group(path).map(|g| g.join(" "));
        let up = "0::/user.slice/user@1000.service/app.slice/";
        for (unit, want) in [
            (
                "app-gnome-org.gnome.Nautilus-42.scope",
                "gnome-org.gnome.Nautilus org.gnome.Nautilus",
            ),
            (r"app-google\x2dchrome@1a2b.service", "google-chrome"),
            ("snap.firefox.firefox-1a2b.scope", "firefox_firefox"),
        ] {
            assert_eq!(first(&format!("{up}{unit}")).as_deref(), Some(want));
        }
        assert_eq!(first("0::/init.scope"), None);
        let user = "/user.slice/user@1000.service";
        let path = format!("0::{user}/app.slice/app-gnome-files-42.scope");
        assert_eq!(
            unit(&path),
            Some((user.into(), "app-gnome-files-42.scope".into()))
        );
        assert_eq!(unit("0::/user.slice/user@1000.service/session.slice"), None);
        assert_eq!(anonymous("VmRSS: 9 kB\nRssAnon:\t   2 kB\n"), Some(2048));
    }
}
