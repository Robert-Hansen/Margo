//! Frames per second of the game in front, with temperatures and load. Windows and the X
//! server report every picture a program shows; counting those needs no change to the game
//! itself. macOS tells no other program, so there games are noticed but not counted.
use super::*;
use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
};

pub const KIND: usize = kinds::GAME;
/// Pictures of the last ten seconds are kept, in units of 100 ns.
pub const KEEP: i64 = 100_000_000;
pub const SECOND: i64 = 10_000_000;
/// Programs that draw all the time but are not games.
pub const OTHERS: [&str; 42] = [
    "dwm",
    "explorer",
    "margo",
    "margo-player",
    "edge-deck",
    "chrome",
    "msedge",
    "msedgewebview2",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "claude",
    "code",
    "discord",
    "steam",
    "steamwebhelper",
    "wallpaper32",
    "wallpaper64",
    "searchhost",
    "startmenuexperiencehost",
    "shellexperiencehost",
    "windowsterminal",
    "applicationframehost",
    "icue",
    "radeonsoftware",
    "vlc",
    "mpc-hc64",
    "mpc-be64",
    "obs64",
    "powerpnt",
    "netflix",
    "gnome-shell",
    "plasmashell",
    "kwin_x11",
    "soffice.bin",
    "totem",
    "mpv",
    "celluloid",
    "google-chrome",
    "chromium",
    "firefox-bin",
];
/// Whether this system tells how often other programs draw.
pub const COUNTS: bool = !cfg!(target_os = "macos");
pub const NO_GAME: (&str, &str) = if COUNTS {
    (id!("game-none"), id!("game-none-hint"))
} else {
    (id!("game-none"), id!("game-none-mac"))
};
pub const FILE: &str = "game-history.json";
/// Games that are remembered, and the points of each line.
pub const GAMES: usize = 40;
pub const POINTS: usize = 60;
/// Shorter visits are not worth a note.
pub const SHORTEST: u32 = 60;
/// Frame times are counted in steps of a quarter millisecond, up to a quarter second.
pub const STEPS: usize = 1000;
pub const STEP: i64 = 2500;

/// One finished game.
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub name: String,
    /// The end, in seconds since 1970.
    pub at: i64,
    pub seconds: u32,
    pub average: f32,
    pub low: f32,
    pub line: Vec<f32>,
}

/// The game that runs now.
pub struct Session {
    pub process: u32,
    pub name: String,
    /// Seconds in which it looked like a game.
    pub sure: u8,
    /// Frames per second, once for each second it was in front.
    pub paces: Vec<f32>,
    pub times: Vec<u32>,
    pub last: Option<i64>,
}

impl Session {
    pub fn new(process: u32, name: String) -> Self {
        Self {
            process,
            name,
            sure: 0,
            paces: Vec::new(),
            times: vec![0; STEPS],
            last: None,
        }
    }

    pub fn frame(&mut self, at: i64) {
        if let Some(gap) = self.last.replace(at).map(|last| at - last)
            && (1..2 * SECOND).contains(&gap)
        {
            self.times[((gap / STEP) as usize).min(STEPS - 1)] += 1
        }
    }

    /// The slowest one percent of all pictures.
    pub fn low(&self) -> f32 {
        let all: u32 = self.times.iter().sum();
        let mut left = all / 100;
        for (i, n) in self.times.iter().enumerate().rev() {
            if *n > left {
                return SECOND as f32 / ((i as f32 + 0.5) * STEP as f32);
            }
            left -= n
        }
        0.
    }

    pub fn finish(self, at: i64) -> Option<Game> {
        let count = self.paces.len();
        if self.sure < SURE || (count as u32) < SHORTEST {
            return None;
        }
        let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32;
        let average = mean(&self.paces);
        let line = (0..POINTS)
            .map(|i| mean(&self.paces[i * count / POINTS..((i + 1) * count).div_ceil(POINTS)]))
            .collect();
        Some(Game {
            low: self.low().min(average),
            name: self.name,
            at,
            seconds: count as u32,
            average,
            line,
        })
    }
}

/// Seconds before something counts as a game.
pub const SURE: u8 = 3;

#[derive(Default)]
pub struct Counter {
    pub on: bool,
    pub denied: bool,
    pub shown: Option<HashMap<u32, VecDeque<i64>>>,
    pub game: Option<(u32, String)>,
    pub session: Option<Session>,
    pub history: Option<Vec<Game>>,
    /// The old game on screen, and since when.
    pub look: Option<(usize, Instant)>,
}

pub static COUNTER: Mutex<Counter> = Mutex::new(Counter {
    on: false,
    denied: false,
    shown: None,
    game: None,
    session: None,
    history: None,
    look: None,
});

#[derive(Clone, PartialEq, Debug)]
pub struct Pace {
    pub fps: f32,
    /// The slowest one percent of the pictures, as frames per second.
    pub low: f32,
}

impl Counter {
    pub fn add(&mut self, process: u32, at: i64) {
        let list = self
            .shown
            .get_or_insert_default()
            .entry(process)
            .or_default();
        list.push_back(at);
        if let Some(s) = self.session.as_mut().filter(|s| s.process == process) {
            s.frame(at)
        }
        while list.front().is_some_and(|t| *t + KEEP < at) {
            list.pop_front();
        }
    }

    pub fn pace(&self, process: u32, now: i64) -> Option<Pace> {
        let list = self.shown.as_ref()?.get(&process)?;
        let last = *list.back()?;
        // Reports arrive about a second late.
        if now - last > 3 * SECOND {
            return None;
        }
        let recent = list.iter().filter(|t| **t > last - SECOND).count();
        let mut gaps: Vec<i64> = list
            .iter()
            .zip(list.iter().skip(1))
            .map(|(a, b)| b - a)
            .collect();
        gaps.sort_unstable();
        let slow = gaps.get(gaps.len().saturating_sub(1 + gaps.len() / 100))?;
        (recent > 4).then(|| Pace {
            fps: recent as f32,
            low: (SECOND as f32 / (*slow).max(1) as f32).min(recent as f32),
        })
    }
}

/// The present moment the way Windows stamps its reports.
pub fn clock() -> i64 {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    since.as_nanos() as i64 / 100 + 116_444_736_000_000_000
}

/// Whether a game runs, also while another window is in front of it.
pub fn playing() -> bool {
    let c = COUNTER.lock().unwrap();
    c.session.as_ref().is_some_and(|s| s.sure >= SURE)
}

impl Counter {
    /// Follow the game in front. `full` says whether its window fills a display.
    pub fn second(
        &mut self,
        front: Option<(u32, String, bool)>,
        alive: impl Fn(u32) -> bool,
        now: i64,
    ) {
        if self.session.as_ref().is_some_and(|s| !alive(s.process)) {
            self.close()
        }
        let Some((process, name, full)) = front.filter(|f| plays(&f.1)) else {
            return;
        };
        self.game = Some((process, name.clone()));
        let pace = self.pace(process, now);
        // Without permission to count, a window that fills the display has to do.
        let fast = self.denied || pace.as_ref().is_some_and(|p| p.fps >= 20.);
        match &self.session {
            Some(s) if s.process == process => {}
            // Something else that fills the display takes over once it is sure.
            Some(s) if s.sure >= SURE => return,
            _ if full && fast => self.session = Some(Session::new(process, name)),
            _ => return,
        }
        let Some(s) = &mut self.session else { return };
        if full && fast {
            s.sure = (s.sure + 1).min(SURE)
        } else if s.sure < SURE {
            self.session = None;
            return;
        }
        // Four hours in seconds are enough for one line.
        if let Some(p) = pace
            && s.paces.len() < 14_400 * 3
        {
            s.paces.push(p.fps)
        }
    }

    pub fn close(&mut self) {
        let now = Local::now().timestamp();
        if let Some(game) = self.session.take().and_then(|s| s.finish(now)) {
            if voice::preview() {
                self.history.get_or_insert_default().insert(0, game)
            } else {
                self.note(game, Path::new(FILE))
            }
        }
    }

    /// Reads the old games once. None stays while the file is there but cannot be read.
    pub fn load(&mut self, file: &Path) {
        if self.history.is_none() {
            self.history = profiles::record(file)
        }
    }

    fn note(&mut self, game: Game, file: &Path) {
        self.load(file);
        // One game less is better than writing over all the others.
        let Some(list) = &mut self.history else {
            return;
        };
        list.insert(0, game);
        list.truncate(GAMES);
        let _ = profiles::replace(file, &serde_json::to_vec(list).unwrap());
    }
}

pub fn plays(name: &str) -> bool {
    !name.is_empty() && !OTHERS.contains(&name.to_lowercase().as_str())
}

/// End the reports, also when the app closes.
pub fn stop() {
    let mut c = COUNTER.lock().unwrap();
    c.close();
    c.on = false;
    c.shown = None;
    c.game = None;
    if !cfg!(any(test, feature = "testing")) {
        system::end()
    }
}

#[cfg(windows)]
pub mod system {
    use super::*;
    use windows::{
        Win32::{
            Foundation::{CloseHandle, ERROR_SUCCESS, RECT},
            Graphics::Gdi::*,
            System::{Diagnostics::Etw::*, Threading::*},
            UI::WindowsAndMessaging::*,
        },
        core::{GUID, PCWSTR, PWSTR, w},
    };

    const NAME: PCWSTR = w!("Margo frames");
    /// The part of Windows that shows pictures of Direct3D 10 and later.
    const DXGI: GUID = GUID::from_u128(0xCA11C036_0102_4A2D_A6AD_F03CFED5D3C9);
    /// Its two reports about a new picture.
    const SHOWS: [u16; 2] = [42, 55];

    /// Settings with room for the name that Windows writes behind them.
    #[repr(C)]
    struct Session {
        settings: EVENT_TRACE_PROPERTIES,
        name: [u16; 128],
    }

    fn session() -> Box<Session> {
        // SAFETY: The structure holds numbers only, for which zero is a value.
        let mut s: Box<Session> = Box::new(unsafe { std::mem::zeroed() });
        s.settings.Wnode.BufferSize = std::mem::size_of::<Session>() as u32;
        s.settings.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        s.settings.Wnode.ClientContext = 1;
        s.settings.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        s.settings.FlushTimer = 1;
        s.settings.BufferSize = 64;
        s.settings.LoggerNameOffset = std::mem::offset_of!(Session, name) as u32;
        s
    }

    pub fn end() {
        let mut s = session();
        // SAFETY: The settings know their size, which includes the room for the name
        // behind them.
        unsafe {
            let _ = ControlTraceW(
                CONTROLTRACE_HANDLE::default(),
                NAME,
                &mut s.settings,
                EVENT_TRACE_CONTROL_STOP,
            );
        }
    }

    unsafe extern "system" fn shown(record: *mut EVENT_RECORD) {
        // SAFETY: Windows calls this with a record that is alive until it returns.
        let head = unsafe { &(*record).EventHeader };
        if head.ProviderId == DXGI && SHOWS.contains(&head.EventDescriptor.Id) {
            COUNTER.lock().unwrap().add(head.ProcessId, head.TimeStamp)
        }
    }

    /// Listen until the session ends.
    pub fn count() {
        // One that is left over from a crash would block the name.
        end();
        let mut s = session();
        let mut handle = CONTROLTRACE_HANDLE::default();
        // SAFETY: The settings, the filter and what it points to live through both calls,
        // and know their sizes.
        let allowed = unsafe {
            StartTraceW(&mut handle, NAME, &mut s.settings) == ERROR_SUCCESS && {
                // Only the two reports that matter: wanted, unused, count, numbers.
                let mut wanted = [1u16, SHOWS.len() as u16, SHOWS[0], SHOWS[1]];
                let mut filter = EVENT_FILTER_DESCRIPTOR {
                    Ptr: wanted.as_mut_ptr() as u64,
                    Size: std::mem::size_of_val(&wanted) as u32,
                    Type: EVENT_FILTER_TYPE_EVENT_ID,
                };
                let options = ENABLE_TRACE_PARAMETERS {
                    Version: ENABLE_TRACE_PARAMETERS_VERSION_2,
                    EnableProperty: 0,
                    ControlFlags: 0,
                    SourceId: GUID::zeroed(),
                    EnableFilterDesc: &mut filter,
                    FilterDescCount: 1,
                };
                EnableTraceEx2(
                    handle,
                    &DXGI,
                    EVENT_CONTROL_CODE_ENABLE_PROVIDER.0,
                    TRACE_LEVEL_INFORMATION as u8,
                    0,
                    0,
                    0,
                    Some(&options),
                ) == ERROR_SUCCESS
            }
        };
        if !allowed {
            end();
            COUNTER.lock().unwrap().denied = true;
            return;
        }
        // SAFETY: Zero is a value for every field of `log`. The name is a constant, and
        // the function it calls keeps nothing.
        unsafe {
            let mut log: EVENT_TRACE_LOGFILEW = std::mem::zeroed();
            log.LoggerName = PWSTR(NAME.0.cast_mut());
            log.Anonymous1.ProcessTraceMode =
                PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
            log.Anonymous2.EventRecordCallback = Some(shown);
            let reader = OpenTraceW(&mut log);
            let _ = ProcessTrace(&[reader], None, None);
            let _ = CloseTrace(reader);
        }
    }

    pub fn alive(process: u32) -> bool {
        // SAFETY: The handle is checked, only used here and closed once.
        unsafe {
            let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
                return false;
            };
            let mut code = 0;
            let read = GetExitCodeProcess(handle, &mut code);
            let _ = CloseHandle(handle);
            // The number Windows gives for a process that has not ended.
            read.is_ok() && code == 259
        }
    }

    /// The program whose window is in front, and whether it fills a display.
    pub fn front() -> Option<(u32, String, bool)> {
        // SAFETY: Windows checks the window. `display` knows its size, `path` goes with
        // its length, and the handle is closed once.
        unsafe {
            let mut process = 0;
            let window = GetForegroundWindow();
            GetWindowThreadProcessId(window, Some(&mut process));
            let mut place = RECT::default();
            let mut display = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let near = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            let full = GetWindowRect(window, &mut place).is_ok()
                && GetMonitorInfoW(near, &mut display).as_bool()
                && place == display.rcMonitor;
            if process == 0 {
                return None;
            }
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
            let mut path = [0u16; 1024];
            let mut size = path.len() as u32;
            let read = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut size,
            );
            let _ = CloseHandle(handle);
            read.ok()?;
            let path = String::from_utf16_lossy(&path[..size as usize]);
            let name = std::path::Path::new(&path).file_stem()?;
            Some((process, name.to_string_lossy().into_owned(), full))
        }
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn try_it() -> (bool, usize) {
        std::thread::spawn(count);
        std::thread::sleep(std::time::Duration::from_secs(4));
        let c = COUNTER.lock().unwrap();
        let seen = c.shown.as_ref().map_or(0, std::collections::HashMap::len);
        let denied = c.denied;
        drop(c);
        super::system::end();
        (denied, seen)
    }
}

#[cfg(not(windows))]
pub mod system {
    use super::*;
    #[cfg(target_os = "linux")]
    use std::sync::Arc;

    pub fn alive(process: u32) -> bool {
        // A process of someone else is there too, although it takes no signals.
        // SAFETY: Signal 0 is not sent. It only asks whether the process is there.
        let sent = unsafe { libc::kill(process as i32, 0) } == 0;
        sent || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }

    #[cfg(target_os = "linux")]
    static LINE: Mutex<Option<Arc<crate::x11::Counter>>> = Mutex::new(None);

    #[cfg(target_os = "linux")]
    pub fn count() {
        let Some(line) = crate::x11::Counter::open().map(Arc::new) else {
            COUNTER.lock().unwrap().denied = true;
            return;
        };
        *LINE.lock().unwrap() = Some(line.clone());
        // The server counts microseconds from a start of its own.
        let mut start = None;
        while LINE
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|l| Arc::ptr_eq(l, &line))
        {
            let mut seen = Vec::new();
            if !line.read(|process, at| seen.push((process, at as i64 * 10))) {
                break;
            }
            if !seen.is_empty() {
                let mut c = COUNTER.lock().unwrap();
                for (process, at) in seen {
                    let start = *start.get_or_insert_with(|| clock() - at);
                    c.add(process, start + at)
                }
            }
            // Each picture has its own time, so nothing is lost by looking rarely.
            std::thread::sleep(std::time::Duration::from_millis(100))
        }
    }

    #[cfg(target_os = "linux")]
    pub fn end() {
        *LINE.lock().unwrap() = None
    }

    #[cfg(target_os = "linux")]
    pub fn front() -> Option<(u32, String, bool)> {
        let (window, process, full) = crate::x11::front()?;
        let name = program(process)?;
        if let Some(line) = LINE.lock().unwrap().as_ref() {
            line.retain(alive);
            if plays(&name) {
                line.add(window, process)
            }
        }
        Some((process, name, full))
    }

    /// Games for Windows run inside Wine, which names the process after them.
    #[cfg(target_os = "linux")]
    fn program(process: u32) -> Option<String> {
        let exe = std::fs::read_link(format!("/proc/{process}/exe")).ok();
        let file = exe.and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned()));
        file.filter(|f| !f.starts_with("wine")).or_else(|| {
            let name = std::fs::read_to_string(format!("/proc/{process}/comm")).ok()?;
            let name = name.trim();
            Some(name.strip_suffix(".exe").unwrap_or(name).to_owned())
        })
    }

    #[cfg(target_os = "macos")]
    pub fn count() {
        // Only the window in front tells that a game runs.
        COUNTER.lock().unwrap().denied = true
    }

    #[cfg(target_os = "macos")]
    pub fn end() {}

    #[cfg(target_os = "macos")]
    pub fn front() -> Option<(u32, String, bool)> {
        static LAST: Mutex<Option<(u32, bool)>> = Mutex::new(None);
        let (process, full) = crate::mac::front()?;
        let path = crate::mac::program(process)?;
        let mut last = LAST.lock().unwrap();
        let game = match *last {
            Some((p, game)) if p == process => game,
            _ => is_game(&path.to_string_lossy(), |file| std::fs::read(file).ok()),
        };
        *last = Some((process, game));
        let name = path.file_stem()?.to_string_lossy().into_owned();
        game.then_some((process, name, full))
    }
}

/// Whether an app of macOS says that it is a game, or comes from Steam.
#[cfg(any(target_os = "macos", test))]
pub fn is_game(path: &str, read: impl Fn(String) -> Option<Vec<u8>>) -> bool {
    if path.contains("/steamapps/common/") {
        return true;
    }
    let Some((app, _)) = path.split_once(".app/") else {
        return false;
    };
    let facts = read(format!("{app}.app/Contents/Info.plist")).unwrap_or_default();
    // "public.app-category.games", "public.app-category.puzzle-games" and so on.
    let text = String::from_utf8_lossy(&facts);
    text.match_indices("public.app-category.").any(|(i, m)| {
        let kind = text[i + m.len()..].split(|c: char| !(c.is_ascii_lowercase() || c == '-'));
        kind.into_iter()
            .next()
            .is_some_and(|k| k.ends_with("games"))
    })
}

/// The processor's temperature, when a monitoring program reports it.
pub fn processor(sensors: &[devices::Sensor]) -> Option<f32> {
    let all: Vec<_> = sensors
        .iter()
        .filter(|s| s.unit == "°C" && s.key.to_lowercase().contains("cpu"))
        .collect();
    ["tctl", "package", "average", ""].iter().find_map(|part| {
        all.iter()
            .find(|s| s.short.to_lowercase().contains(part))
            .and_then(|s| s.value)
            .filter(|v| *v > 0.)
    })
}

#[cfg(test)]
mod tests;
