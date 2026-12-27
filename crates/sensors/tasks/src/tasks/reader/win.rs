//! Open apps on Windows.
use super::*;
use std::path::Path;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Performance::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::BOOL;
use windows::core::HSTRING;
use windows::core::PWSTR;
use windows::core::w;

/// Programs under which others start without belonging to them.
pub const SHELLS: [&str; 9] = [
    "explorer.exe",
    "services.exe",
    "svchost.exe",
    "wininit.exe",
    "winlogon.exe",
    "userinit.exe",
    "sihost.exe",
    "smss.exe",
    "taskhostw.exe",
];

#[derive(Clone, Default, Debug)]
pub struct Process {
    pub id: u32,
    pub parent: u32,
    pub name: String,
    pub start: i64,
    pub time: i64,
    pub memory: i64,
    pub moved: i64,
    pub session: u32,
    /// How soon it gets the processor. A higher number goes first.
    pub base: i32,
}

/// How soon a process gets the processor when nobody changed it.
const NORMAL: i32 = 8;

/// The program that a helper with windows belongs to.
pub fn alias(name: &str) -> &str {
    match name {
        "steamwebhelper.exe" => "steam.exe",
        name => name,
    }
}

/// The app each process belongs to: its own program if that has a window, else the program that
/// started it.
pub fn owners(all: &[Process], windowed: &[String]) -> HashMap<u32, String> {
    let by: HashMap<u32, &Process> = all.iter().map(|p| (p.id, p)).collect();
    let has = |name: &str| windowed.iter().any(|w| w == name);
    all.iter()
        .filter(|p| p.id > 4)
        .map(|p| {
            let mut found = alias(&p.name);
            let mut at = p;
            for _ in 0..16 {
                if has(found) || SHELLS.contains(&found) {
                    break;
                }
                // A parent that started later only has the number of the real one.
                let up = by.get(&at.parent);
                let Some(up) = up.filter(|u| u.start <= at.start && u.id > 4) else {
                    break;
                };
                if SHELLS.contains(&up.name.as_str()) {
                    break;
                }
                at = up;
                found = alias(&up.name);
            }
            (p.id, found.to_string())
        })
        .collect()
}

/// A name for people, from the description of a program or else from its file name.
pub fn title(described: &str, file: &str) -> String {
    let text = described
        .replace(['®', '™'], "")
        .replace("(R)", "")
        .replace("(TM)", "");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if !text.is_empty() && text.chars().count() <= 40 && !text.to_lowercase().ends_with(".exe") {
        return text;
    }
    let stem = file.strip_suffix(".exe").unwrap_or(file);
    let mut letters = stem.chars();
    letters
        .next()
        .map_or_default(|c| c.to_uppercase().chain(letters).collect())
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtQuerySystemInformation(class: u32, data: *mut u8, size: u32, used: *mut u32) -> i32;
}
pub const PROCESSES: u32 = 5;
pub const TOO_SMALL: i32 = 0xC000_0004_u32 as i32;

/// All processes from a single question to Windows, without opening any of them.
pub fn processes(data: &mut Vec<u64>) -> Vec<Process> {
    let mut used = 0;
    for _ in 0..5 {
        let size = (data.len() * 8) as u32;
        // SAFETY: The size is that of `data`.
        let state = unsafe {
            NtQuerySystemInformation(PROCESSES, data.as_mut_ptr().cast(), size, &mut used)
        };
        if state == 0 {
            let base = data.as_ptr() as usize;
            // SAFETY: These are the bytes of `data`, which has all of them filled and
            // does not change meanwhile.
            let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr().cast(), data.len() * 8) };
            return parse(bytes, used as usize, base);
        }
        if state != TOO_SMALL {
            break;
        }
        // New processes may start before the next try.
        data.resize(used as usize / 8 + 16 * 1024, 0);
    }
    Vec::new()
}

/// Reads the answer, whose layout is that of 64-bit Windows. `base` is where it lay.
pub fn parse(bytes: &[u8], used: usize, base: usize) -> Vec<Process> {
    let bytes = &bytes[..used.min(bytes.len())];
    let mut list = Vec::new();
    let mut at = 0;
    while let Some(part) = bytes.get(at..at + 256) {
        let small = |o: usize| u32::from_le_bytes(part[o..o + 4].try_into().unwrap());
        let large = |o: usize| i64::from_le_bytes(part[o..o + 8].try_into().unwrap());
        let size = u16::from_le_bytes([part[56], part[57]]) as usize;
        let name = (large(64) as usize)
            .checked_sub(base)
            .and_then(|from| bytes.get(from..from.checked_add(size)?))
            .map(|b| {
                let wide: Vec<_> = b
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();
                String::from_utf16_lossy(&wide).to_lowercase()
            });
        list.push(Process {
            id: small(80),
            parent: small(88),
            name: name.unwrap_or_default(),
            start: large(32),
            time: large(40) + large(48),
            memory: large(8),
            moved: large(232) + large(240),
            session: small(100),
            base: small(72) as i32,
        });
        match small(0) as usize {
            0 => break,
            next => at += next,
        }
    }
    list
}

pub struct Window {
    pub handle: isize,
    pub process: u32,
    pub hung: bool,
    pub small: bool,
    pub hidden: bool,
}

pub fn class(window: HWND) -> String {
    let mut text = [0; 64];
    // SAFETY: Windows writes no more than the length of the buffer, which it is told.
    let n = unsafe { GetClassNameW(window, &mut text) };
    String::from_utf16_lossy(&text[..n.max(0) as usize])
}

pub fn owner(window: HWND) -> u32 {
    let mut id = 0;
    // SAFETY: `id` is alive, and Windows checks the window.
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
    id
}

/// The windows that a person would call open.
pub fn windows() -> Vec<Window> {
    every_window()
        .into_iter()
        .filter(|w| !w.hidden || w.hung)
        .collect()
}

/// Also those that Windows hides, such as the ones on another virtual desktop.
fn every_window() -> Vec<Window> {
    unsafe extern "system" fn visit(window: HWND, p: LPARAM) -> BOOL {
        // SAFETY: `EnumWindows` below calls this at once with its own list, which nobody
        // else uses meanwhile.
        let list = unsafe { &mut *(p.0 as *mut Vec<Window>) };
        // SAFETY: The window comes from the system in this moment.
        list.extend(unsafe { window_of(window) });
        true.into()
    }

    let mut list = Vec::new();
    // SAFETY: `list` outlives the call, which is done with `visit` when it returns.
    unsafe {
        let _ = EnumWindows(
            Some(visit),
            LPARAM(std::ptr::from_mut::<Vec<Window>>(&mut list) as isize),
        );
    }
    list
}

/// What Windows knows about a window.
///
/// # Safety
///
/// `window` must come from the system in this moment.
pub unsafe fn window_of(window: HWND) -> Option<Window> {
    // SAFETY: Windows checks the window. `hidden` has the size that is given.
    unsafe {
        if !IsWindowVisible(window).as_bool() || GetWindowTextLengthW(window) == 0 {
            return None;
        }
        let style = GetWindowLongW(window, GWL_EXSTYLE) as u32;
        let app = style & WS_EX_APPWINDOW.0 != 0;
        let owned = GetWindow(window, GW_OWNER).is_ok_and(|o| !o.is_invalid());
        if !app && (owned || style & WS_EX_TOOLWINDOW.0 != 0) {
            return None;
        }
        let mut hidden = 0u32;
        let _ = DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            std::ptr::from_mut::<u32>(&mut hidden).cast(),
            size_of::<u32>() as u32,
        );
        let (mut window, mut hung) = (window, IsHungAppWindow(window).as_bool());
        let kind = class(window);
        // Windows puts a pale copy in front of a window that does not respond.
        if kind == "Ghost" {
            window = ghost(window)?;
            hung = true;
        }
        if matches!(kind.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return None;
        }
        let mut process = owner(window);
        // Apps from the Store live inside a frame of Windows.
        if kind == "ApplicationFrameWindow" {
            process = inside(window, process)?;
        }
        Some(Window {
            handle: window.0 as isize,
            process,
            hung,
            small: IsIconic(window).as_bool(),
            hidden: hidden != 0,
        })
    }
}

pub fn ghost(window: HWND) -> Option<HWND> {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn HungWindowFromGhostWindow(window: isize) -> isize;
    }
    // SAFETY: The function is part of every Windows that Margo runs on, and only takes a
    // number.
    let real = unsafe { HungWindowFromGhostWindow(window.0 as isize) };
    (real != 0).then_some(HWND(real as *mut _))
}

pub fn inside(window: HWND, frame: u32) -> Option<u32> {
    unsafe extern "system" fn visit(child: HWND, p: LPARAM) -> BOOL {
        // SAFETY: `EnumChildWindows` below calls this at once with its own numbers, which
        // nobody else uses meanwhile.
        let found = unsafe { &mut *(p.0 as *mut [u32; 2]) };
        let id = owner(child);
        if id != found[0] {
            found[1] = id
        }
        (found[1] == 0).into()
    }

    let mut found = [frame, 0];
    // SAFETY: `found` outlives the call, which is done with `visit` when it returns.
    unsafe {
        let _ = EnumChildWindows(
            Some(window),
            Some(visit),
            LPARAM(std::ptr::from_mut::<[u32; 2]>(&mut found) as isize),
        );
    }
    (found[1] != 0).then_some(found[1])
}

/// Asks Windows how busy each process keeps the graphics card.
pub struct Graphics {
    pub query: PDH_HQUERY,
    pub counter: PDH_HCOUNTER,
    pub data: Vec<u64>,
}

impl Graphics {
    pub fn open() -> Option<Self> {
        let mut query = PDH_HQUERY::default();
        let mut counter = PDH_HCOUNTER::default();
        // SAFETY: Both handles are alive, the path is a constant, and the question is
        // closed when it fails here.
        unsafe {
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let path = w!("\\GPU Engine(*)\\Utilization Percentage");
            if PdhAddEnglishCounterW(query, path, 0, &mut counter) != 0 {
                PdhCloseQuery(query);
                return None;
            }
            PdhCollectQueryData(query);
        }
        Some(Self {
            query,
            counter,
            data: Vec::new(),
        })
    }

    /// The process, the part of the card and its load.
    pub fn read(&mut self) -> Vec<(u32, String, f32)> {
        let mut list = Vec::new();
        // SAFETY: The first call tells the size, and `data` is made that large, on a
        // boundary of 8 bytes as the entries need. Their names are inside it too. Of the
        // values only the number was asked for.
        unsafe {
            PdhCollectQueryData(self.query);
            let (mut size, mut count) = (0, 0);
            let kind = PDH_FMT_DOUBLE;
            PdhGetFormattedCounterArrayW(self.counter, kind, &mut size, &mut count, None);
            self.data.resize(size as usize / 8 + 1, 0);
            let items = self.data.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            let into = Some(items);
            if PdhGetFormattedCounterArrayW(self.counter, kind, &mut size, &mut count, into) != 0 {
                return list;
            }
            for item in std::slice::from_raw_parts(items, count as usize) {
                let value = item.FmtValue.Anonymous.doubleValue as f32;
                if item.FmtValue.CStatus != 0 || value < 0.05 {
                    continue;
                }
                let name = item.szName.to_string().unwrap_or_default();
                if let Some((id, part)) = engine(&name) {
                    list.push((id, part.into(), value))
                }
            }
        }
        list
    }
}

impl Drop for Graphics {
    fn drop(&mut self) {
        // SAFETY: The question was open until now and is closed once.
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

/// `pid_12_luid_0x0_0x1_phys_0_eng_3_engtype_3D` is process 12 and the rest.
pub fn engine(name: &str) -> Option<(u32, &str)> {
    let (id, part) = name.strip_prefix("pid_")?.split_once('_')?;
    Some((id.parse().ok()?, part))
}

pub fn path(id: u32) -> Option<String> {
    // SAFETY: The handle is checked and closed once. `text` goes with its length.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let mut text = [0u16; 1024];
        let mut size = text.len() as u32;
        let read = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(text.as_mut_ptr()),
            &mut size,
        );
        let _ = CloseHandle(process);
        read.ok()?;
        Some(String::from_utf16_lossy(&text[..size as usize]))
    }
}

/// What the maker calls the program.
pub fn description(path: &str) -> Option<String> {
    let file = HSTRING::from(path);
    // SAFETY: Windows only reads the name of the file.
    let size = unsafe { GetFileVersionInfoSizeW(&file, None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    // SAFETY: `data` is as large as Windows asked for.
    unsafe { GetFileVersionInfoW(&file, None, size, data.as_mut_ptr().cast()) }.ok()?;
    // Windows answers with a place inside `data`, so it is read from there and never beyond.
    let ask = |key: &str| {
        let (mut at, mut size) = (std::ptr::null_mut(), 0);
        let key = HSTRING::from(key);
        // SAFETY: `data` is what Windows wrote above, and the rest outlives the call.
        let found = unsafe { VerQueryValueW(data.as_ptr().cast(), &key, &mut at, &mut size) };
        let from = (at as usize).checked_sub(data.as_ptr() as usize)?;
        let rest = data.get(from..)?;
        (found.as_bool() && size > 0).then_some((rest, size as usize))
    };
    let (bytes, size) = ask("\\VarFileInfo\\Translation")?;
    let &[a, b, c, d, ..] = bytes.get(..size)? else {
        return None;
    };
    let (tongue, signs) = (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]));
    // The size of a text counts its signs, which have two bytes each.
    let (bytes, size) = ask(&format!(
        "\\StringFileInfo\\{tongue:04x}{signs:04x}\\FileDescription"
    ))?;
    let wide = bytes.get(..size * 2)?.as_chunks::<2>().0;
    let wide: Vec<_> = wide.iter().map(|c| u16::from_le_bytes(*c)).collect();
    let text = String::from_utf16_lossy(&wide);
    Some(text.trim_end_matches('\0').trim().to_string())
}

pub struct Card {
    pub name: String,
    pub icon: Option<rune::Pixels>,
    pub color: usize,
    /// It belongs to Windows, so it is no app unless it has a window.
    pub system: bool,
}

pub fn card(id: u32, file: &str, color: usize) -> Card {
    let path = path(id).unwrap_or_default();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let described = description(&path).unwrap_or_default();
    Card {
        name: match file {
            "explorer.exe" => t!("tasks-file-explorer").into(),
            _ => title(&described, file),
        },
        icon: folder::sharp_icon(Path::new(&path)),
        color,
        system: path.is_empty() || path.to_lowercase().starts_with(&windows.to_lowercase()),
    }
}

/// The icons of apps in the Start menu, by their names.
pub fn installed(names: &[&str]) -> Vec<Icon> {
    let mut links = Vec::new();
    for root in ["APPDATA", "ProgramData"]
        .map(std::env::var_os)
        .into_iter()
        .flatten()
    {
        let mut folders = vec![Path::new(&root).join("Microsoft/Windows/Start Menu/Programs")];
        while let Some(folder) = folders.pop() {
            for item in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = item.path();
                if item.file_type().is_ok_and(|t| t.is_dir()) {
                    folders.push(path)
                } else if path.extension().is_some_and(|e| e == "lnk") {
                    links.push(path)
                }
            }
        }
    }
    let find = |name: &&str| {
        // "Blender 5.3" is Blender, but "Discord Helper" is something else.
        let same = |p: &&std::path::PathBuf| {
            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
            let rest = stem.strip_prefix(*name);
            rest.is_some_and(|r| !r.chars().any(char::is_alphabetic))
        };
        (links.iter().filter(same).find_map(|p| behind(p)), None)
    };
    // The shell wants a thread that is set up for it.
    std::thread::scope(|s| s.spawn(|| names.iter().map(find).collect()).join()).unwrap_or_default()
}

/// The icon that a shortcut shows.
pub fn behind(link: &Path) -> Option<rune::Pixels> {
    use windows::{
        Win32::{System::Com::*, UI::Shell::*},
        core::Interface,
    };

    let text = |wide: &[u16]| {
        let end = wide.iter().position(|c| *c == 0).unwrap_or(wide.len());
        String::from_utf16_lossy(&wide[..end])
    };
    // SAFETY: COM may have been running already, which is fine. Every text goes with its
    // length.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = shell.cast().ok()?;
        file.Load(&HSTRING::from(link), STGM_READ).ok()?;
        let (mut wide, mut index) = ([0u16; 260], 0);
        let _ = shell.GetIconLocation(&mut wide, &mut index);
        let own = text(&wide);
        if index == 0
            && !own.is_empty()
            && let Some(icon) = folder::sharp_icon(Path::new(&own))
        {
            return Some(icon);
        }
        shell.GetPath(&mut wide, std::ptr::null_mut(), 0).ok()?;
        folder::sharp_icon(Path::new(&text(&wide)))
    }
}

#[derive(Default)]
pub struct Memory {
    /// Processor time and bytes of each process, by its number and start.
    pub last: HashMap<(u32, i64), (i64, i64)>,
    pub at: Option<Instant>,
    pub cards: HashMap<String, Card>,
    /// Apps that had a window or were busy. They stay in the list until they end.
    pub known: Vec<String>,
    pub old: HashMap<String, App>,
}

pub struct Source {
    pub graphics: Option<Graphics>,
    pub data: Vec<u64>,
    pub memory: Memory,
}

impl Source {
    pub fn open() -> Self {
        Self {
            graphics: Graphics::open(),
            data: Vec::new(),
            memory: Memory::default(),
        }
    }

    pub fn next(&mut self) -> Option<Look> {
        let list = processes(&mut self.data);
        self.memory.next(list, windows(), self.graphics.as_mut())
    }
}

impl Memory {
    pub fn next(
        &mut self,
        all: Vec<Process>,
        windows: Vec<Window>,
        graphics: Option<&mut Graphics>,
    ) -> Option<Look> {
        let now = Instant::now();
        let passed = self
            .at
            .replace(now)
            .map(|t| (now - t).as_secs_f32().max(0.01));
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get) as f32;
        let mut last = HashMap::with_capacity(all.len());
        let mut each: HashMap<u32, Use> = HashMap::with_capacity(all.len());
        for p in &all {
            let key = (p.id, p.start);
            last.insert(key, (p.time, p.moved));
            // Process 0 counts the time in which the processor rests.
            if p.id == 0 {
                continue;
            }
            let seconds = passed.unwrap_or(1.);
            let (time, moved) = match self.last.get(&key) {
                Some(old) => (p.time - old.0, p.moved - old.1),
                None => (0, 0),
            };
            each.insert(
                p.id,
                [
                    time.max(0) as f32 / 1e7 / seconds / cores * 100.,
                    0.,
                    gigabytes(p.memory.max(0) as u64),
                    moved.max(0) as f32 / 1e6 / seconds,
                ],
            );
        }
        self.last = last;
        passed?;
        let loads = graphics.map_or_default(Graphics::read);
        // The load of a program is that of the busiest part of the card.
        let load = |wanted: &dyn Fn(u32) -> bool| {
            let mut parts: HashMap<&str, f32> = HashMap::new();
            for (id, part, value) in &loads {
                if wanted(*id) {
                    *parts.entry(part).or_default() += value
                }
            }
            parts.into_values().fold(0., f32::max).min(100.)
        };
        let mine = std::process::id();
        let session = all.iter().find(|p| p.id == mine).map_or(0, |p| p.session);
        let names: HashMap<u32, &str> = all.iter().map(|p| (p.id, alias(&p.name))).collect();
        let mut windowed: Vec<String> = windows
            .iter()
            .filter_map(|w| names.get(&w.process).map(std::string::ToString::to_string))
            .collect();
        windowed.sort();
        windowed.dedup();
        let owners = owners(&all, &windowed);
        let mut groups: HashMap<&str, Vec<&Process>> = HashMap::new();
        for p in &all {
            if let Some(app) = owners.get(&p.id) {
                groups.entry(app).or_default().push(p)
            }
        }
        let mut look = Look::default();
        let mut memory = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: `memory` is alive and knows its size.
        let _ = unsafe { GlobalMemoryStatusEx(&mut memory) };
        look.room = gigabytes(memory.ullTotalPhys);
        for u in each.values() {
            look.all[CPU] += u[CPU];
            look.all[DISK] += u[DISK];
        }
        look.all[CPU] = look.all[CPU].min(100.);
        look.all[GPU] = load(&|_| true);
        look.all[MEMORY] = gigabytes(memory.ullTotalPhys - memory.ullAvailPhys);
        self.known.retain(|k| groups.contains_key(k.as_str()));
        // SAFETY: It takes nothing and only answers a time.
        let stamp = moment(unsafe { GetSystemTimeAsFileTime() });
        for (&key, members) in &groups {
            let mut uses = Use::default();
            for u in members.iter().filter_map(|p| each.get(&p.id)) {
                for (sum, v) in uses.iter_mut().zip(u) {
                    *sum += v
                }
            }
            let window = windowed.iter().any(|w| w == key);
            let busy = uses[MEMORY] > 0.25 || uses[CPU] > 3.;
            let known = self.known.iter().any(|k| k == key);
            // The desktop is Windows itself, only its folders are an app.
            if !window && (SHELLS.contains(&key) || !(busy || known)) {
                continue;
            }
            let itself: Vec<&Process> = members
                .iter()
                .copied()
                .filter(|p| alias(&p.name) == key)
                .collect();
            let real = itself.iter().filter(|p| p.name == key);
            let first = real.min_by_key(|p| p.start).or(itself.first());
            let Some(&first) = first.filter(|p| window || p.session == session) else {
                continue;
            };
            if !self.cards.contains_key(key) {
                let color = free_color(self.cards.values().map(|k| k.color));
                let card = card(first.id, &first.name, color);
                self.cards.insert(key.to_string(), card);
            }
            let card = &self.cards[key];
            if !window && card.system {
                continue;
            }
            if !known {
                self.known.push(key.to_string())
            }
            uses[GPU] = load(&|id| members.iter().any(|p| p.id == id));
            let shown: Vec<_> = windows
                .iter()
                .filter(|w| names.get(&w.process) == Some(&key))
                .collect();
            let state = if shown.is_empty() {
                State::Background
            } else if shown.iter().any(|w| w.hung) {
                State::Hung
            } else if shown.iter().all(|w| w.small) {
                State::Minimized
            } else {
                State::Running
            };
            let old = self.old.get(key);
            let (past, calm) = follow(old, uses);
            let hung = old.and_then(|o| o.hung).unwrap_or(now);
            look.apps.push(App {
                key: key.to_string(),
                name: card.name.clone(),
                icon: card.icon.clone(),
                picture: None,
                color: card.color,
                state,
                hung: (state == State::Hung).then_some(hung),
                open: ((stamp - first.start).max(0) / 10_000_000) as u64,
                uses,
                calm,
                past,
                ids: itself.iter().map(|p| (p.id, p.start)).collect(),
                windows: shown.iter().map(|w| w.handle).collect(),
                mine: members.iter().any(|p| p.id == mine),
                gentle: (1..NORMAL).contains(&first.base),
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

pub fn moment(t: FILETIME) -> i64 {
    (i64::from(t.dwHighDateTime) << 32) | i64::from(t.dwLowDateTime)
}

/// Does something with each of these processes, unless Windows gave its number to another.
pub fn each(
    ids: &[(u32, i64)],
    rights: PROCESS_ACCESS_RIGHTS,
    act: impl Fn(HANDLE) -> bool,
) -> bool {
    let mut done = false;
    for &(id, start) in ids {
        // SAFETY: The handle is checked, lent to `act` and closed once.
        unsafe {
            let rights = rights | PROCESS_QUERY_LIMITED_INFORMATION;
            let Ok(process) = OpenProcess(rights, false, id) else {
                continue;
            };
            let [mut made, mut a, mut b, mut c] = [FILETIME::default(); 4];
            let times = GetProcessTimes(process, &mut made, &mut a, &mut b, &mut c);
            done |= times.is_ok() && moment(made) == start && act(process);
            let _ = CloseHandle(process);
        }
    }
    done
}

pub fn handle(window: isize) -> HWND {
    HWND(window as *mut _)
}

/// Shows the app in front of all others.
pub fn front(app: &App) -> bool {
    let Some(&window) = app.windows.first() else {
        return false;
    };
    let window = handle(window);
    // SAFETY: Windows checks the window. The one event is zero except for its kind, and goes
    // with its size.
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindowAsync(window, SW_RESTORE);
        }
        // Windows only lets the program that got the last input do this. An empty mouse event,
        // which moves and presses nothing, counts as such.
        let empty = INPUT {
            r#type: INPUT_MOUSE,
            ..Default::default()
        };
        SendInput(&[empty], size_of::<INPUT>() as i32);
        SetForegroundWindow(window).as_bool()
    }
}

/// The processes to end and the windows to ask, for an app that is to be closed.
fn ending(app: &App, open: &[Window]) -> (Vec<(u32, i64)>, Vec<isize>) {
    let own = |id: u32| open.iter().filter(move |w| w.process == id);
    if app.state == State::Hung {
        // Another program with the same file name may be fine and have unsaved work.
        let mut stuck = app.ids.clone();
        stuck.retain(|p| own(p.0).any(|w| w.hung));
        if !stuck.is_empty() {
            return (stuck, Vec::new());
        }
    }
    let ask: Vec<_> = app
        .ids
        .iter()
        .flat_map(|p| own(p.0))
        .map(|w| w.handle)
        .collect();
    // Nobody saw a window, and there is none on another virtual desktop either.
    if ask.is_empty() && app.windows.is_empty() {
        return (app.ids.clone(), ask);
    }
    (Vec::new(), ask)
}

/// Asks an app to close, so that it can still ask about unsaved work. One that does not
/// respond or has no window is ended.
pub fn close(app: &App) -> bool {
    if app.mine {
        return false;
    }
    let (end, ask) = ending(app, &every_window());
    // SAFETY: `each` lends a handle that may end the process.
    let ended = each(&end, PROCESS_TERMINATE, |p| unsafe {
        TerminateProcess(p, 1).is_ok()
    });
    ask.iter().fold(ended, |done, &window| {
        let window = Some(handle(window));
        // SAFETY: Windows checks the window, and the message has no memory with it.
        done | unsafe { PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() }
    })
}

/// Whether this system lets another program bring this app to the front.
pub fn fronts(_: &App) -> bool {
    true
}

/// Whether it can give this app less power, and back again.
pub fn gentles(_: &App) -> bool {
    true
}

/// Whether it tells which apps do not respond.
pub fn hangs() -> bool {
    true
}

/// Whether it tells how each app uses the graphics card.
pub fn graphics() -> bool {
    true
}

/// Lets other apps go first, or stops doing so.
pub fn gentle(app: &App, on: bool) -> bool {
    let flag = if on {
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED
    } else {
        0
    };
    let class = if on {
        BELOW_NORMAL_PRIORITY_CLASS
    } else {
        NORMAL_PRIORITY_CLASS
    };
    // SAFETY: `each` lends a handle that may change the process. `power` goes with its size.
    each(&app.ids, PROCESS_SET_INFORMATION, |p| unsafe {
        let power = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: flag,
            StateMask: flag,
        };
        let _ = SetProcessInformation(
            p,
            ProcessPowerThrottling,
            std::ptr::from_ref::<PROCESS_POWER_THROTTLING_STATE>(&power).cast(),
            size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
        SetPriorityClass(p, class).is_ok()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_for_people() {
        assert_eq!(title("Microsoft® Word", "winword.exe"), "Microsoft Word");
        assert_eq!(title("", "blender.exe"), "Blender");
        assert_eq!(title("setup.exe", "setup.exe"), "Setup");
    }

    #[test]
    fn less_power_is_what_the_app_has_now() {
        let mut memory = Memory::default();
        let mut gentle = |id: u32, base| {
            let app = Process {
                id,
                name: "margo-test.exe".into(),
                start: id.into(),
                base,
                ..Default::default()
            };
            let window = || Window {
                handle: 0,
                process: id,
                hung: false,
                small: false,
                hidden: false,
            };
            memory.next(vec![app.clone()], vec![window()], None);
            let look = memory.next(vec![app], vec![window()], None).unwrap();
            look.apps[0].gentle
        };
        assert!(!gentle(4_000_000_000, 8));
        // Margo may have started again since it gave the app less.
        assert!(gentle(4_000_000_000, 6));
        // The app started again, with full power.
        assert!(!gentle(4_000_000_004, 8));
    }

    #[test]
    fn only_what_is_stuck_or_has_no_window_is_ended() {
        let window = |process: u32, hung, hidden| Window {
            handle: process as isize * 10,
            process,
            hung,
            small: false,
            hidden,
        };
        // Two programs with the same file name.
        let all: Vec<_> = [4_000_000_000, 4_000_000_004]
            .map(|id| Process {
                id,
                name: "margo-test.exe".into(),
                start: id.into(),
                ..Default::default()
            })
            .into();
        let [a, b] = [all[0].id, all[1].id];
        let mut memory = Memory::default();
        let mut app = |hung| {
            let windows = || vec![window(a, hung, false), window(b, false, false)];
            memory.next(all.clone(), windows(), None);
            let look = memory.next(all.clone(), windows(), None).unwrap();
            look.apps[0].clone()
        };
        let both = [window(a, true, false), window(b, false, false)];
        let handles = vec![a as isize * 10, b as isize * 10];
        // The healthy one goes on.
        assert_eq!(ending(&app(true), &both), (vec![(a, a.into())], vec![]));
        // It answers again, or stopped only after somebody looked.
        let well = [window(a, false, false), window(b, false, false)];
        assert_eq!(ending(&app(true), &well), (vec![], handles.clone()));
        assert_eq!(ending(&app(false), &both), (vec![], handles));
        // Its windows are on another virtual desktop.
        let mut away = app(false);
        away.state = State::Background;
        away.windows.clear();
        let hidden = [window(a, false, true)];
        assert_eq!(ending(&away, &hidden), (vec![], vec![a as isize * 10]));
        assert_eq!(ending(&away, &[]), (away.ids.clone(), vec![]));
        // The windows closed meanwhile, so there is nothing left to do.
        assert_eq!(ending(&app(false), &[]), (vec![], vec![]));
    }

    #[test]
    #[ignore = "starts a program and looks at those of this computer"]
    fn reads_the_power_of_a_real_app() {
        use std::os::windows::process::CommandExt;

        for (class, base) in [(NORMAL_PRIORITY_CLASS, 8), (BELOW_NORMAL_PRIORITY_CLASS, 6)] {
            let mut child = std::process::Command::new("ping")
                .args(["-n", "20", "127.0.0.1"])
                .stdout(std::process::Stdio::null())
                .creation_flags(class.0 | CREATE_NO_WINDOW.0)
                .spawn()
                .unwrap();
            let all = processes(&mut Vec::new());
            let found = all.iter().find(|p| p.id == child.id()).map(|p| p.base);
            child.kill().unwrap();
            child.wait().unwrap();
            assert_eq!(found, Some(base));
        }
    }

    #[test]
    fn answers_of_windows() {
        let name = "pid_62560_luid_0x0_0x1AD18_phys_0_eng_0_engtype_3D";
        let part = "luid_0x0_0x1AD18_phys_0_eng_0_engtype_3D";
        assert_eq!(engine(name), Some((62560, part)));
        assert_eq!(engine("other"), None);
        // An answer that breaks off is not read past its end.
        assert!(parse(&[0; 100], 100, 0).is_empty());
    }

    #[test]
    fn programs_say_what_they_are_called() {
        let root = std::env::var("SystemRoot").unwrap();
        let name = description(&format!("{root}\\explorer.exe")).unwrap();
        assert!(!name.is_empty() && !name.contains('\0'));
        // A file without a name, and none at all.
        assert_eq!(description(&format!("{root}\\win.ini")), None);
        assert_eq!(description("nothing.exe"), None);
    }
}
