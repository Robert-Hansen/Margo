pub use margo_layout::folder::*;

use super::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const LIMIT: usize = 24;

pub fn is_macro(s: &Deck, id: u64) -> bool {
    s.layouts
        .iter()
        .flatten()
        .any(|r| r.kind == MACRO && r.id == id)
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub enum Action {
    Notes,
    Calculator,
    Files,
    NextScreen,
    PreviousScreen,
    Play,
    NextTrack,
    Mute,
    PreviousTrack,
    Stop,
    VolumeUp,
    VolumeDown,
    MicMute,
    CycleMic,
    CycleOutput,
    SoundSettings,
    HomeScreen,
    Shortcut(Option<(u32, u32)>),
    Application(Option<PathBuf>),
    YouTubeMusic,
    DiscordMute,
    DiscordDeafen,
    DiscordLeave,
    /// The id of a voice channel.
    DiscordJoin(Option<String>),
    /// Volume in percent.
    Level(u8),
    /// Seconds before the next step of a macro.
    Wait(u8),
    ObsRecord,
    ObsStream,
    ObsMic,
    ObsScene(String),
    LightsOn,
    LightsOff,
}

impl Action {
    pub fn info(&self) -> (&'static str, &'static str, f32) {
        match self {
            Self::Notes => (t!("folder-notes"), "notes", 79.),
            Self::Calculator => (t!("folder-calculator"), "calc", 278.),
            Self::Files => (t!("folder-files"), "files", 237.),
            Self::NextScreen => (t!("common-next-screen"), "right", 170.),
            Self::PreviousScreen => (t!("folder-previous-screen"), "left", 188.),
            Self::Play => (t!("folder-play"), "play", 348.),
            Self::NextTrack => (t!("common-next-track"), "next", 311.),
            Self::Mute => (t!("folder-mute"), "silent", 30.),
            Self::PreviousTrack => (t!("folder-previous-track"), "back", 310.),
            Self::Stop => (t!("folder-stop"), "maximize", 26.),
            Self::VolumeUp => (t!("folder-volume-up"), "speaker", 222.),
            Self::VolumeDown => (t!("folder-volume-down"), "speaker", 265.),
            Self::MicMute => (t!("folder-microphone"), "mic-off", 29.),
            Self::CycleMic => (t!("folder-next-microphone"), "mic", 172.),
            Self::CycleOutput => (t!("folder-next-output"), "speaker", 155.),
            Self::SoundSettings => (t!("folder-sound-settings"), "setup", 236.),
            Self::HomeScreen => (t!("folder-first-screen"), "screen", 205.),
            Self::Shortcut(_) => (t!("common-shortcut"), "keyboard", 290.),
            Self::YouTubeMusic => ("YouTube Music", "play", 350.),
            Self::Application(_) => (t!("folder-app"), "", 259.),
            Self::DiscordMute => (t!("folder-discord-mute"), "mic-off", 275.),
            Self::DiscordDeafen => (t!("folder-discord-deafen"), "deaf", 275.),
            Self::DiscordLeave => (t!("folder-leave-call"), "close", 25.),
            Self::DiscordJoin(_) => (t!("folder-join-channel"), "discord", 275.),
            Self::Level(_) => (t!("folder-set-volume"), "speaker", 200.),
            Self::Wait(_) => (t!("folder-wait"), "replay", 90.),
            Self::ObsRecord => (t!("folder-obs-record"), "record", 20.),
            Self::ObsStream => (t!("folder-obs-stream"), "radio", 300.),
            Self::ObsMic => (t!("folder-obs-microphone"), "mic-off", 20.),
            Self::ObsScene(_) => (t!("folder-obs-scene"), "screen", 300.),
            Self::LightsOn => (t!("folder-lights-on"), "sun", 75.),
            Self::LightsOff => (t!("folder-lights-off"), "moon", 260.),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub action: Action,
}

impl Item {
    pub fn new(action: Action) -> Self {
        Self {
            name: action.info().0.into(),
            action,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Folder {
    pub name: String,
    pub items: Vec<Item>,
}

impl Default for Folder {
    fn default() -> Self {
        Self {
            name: t!("common-shortcuts").into(),
            items: [
                Action::Files,
                Action::Notes,
                Action::Calculator,
                Action::NextScreen,
            ]
            .map(Item::new)
            .into(),
        }
    }
}

impl Folder {
    pub fn parse(raw: &str) -> Self {
        let mut f: Self = serde_json::from_str(raw).unwrap_or_default();
        f.items.truncate(LIMIT);
        f
    }

    pub fn read(s: &Deck, id: u64) -> Self {
        s.work.config(id).map_or_else(
            || {
                if is_macro(s, id) {
                    Self {
                        name: t!("folder-name-macro").into(),
                        items: Vec::new(),
                    }
                } else {
                    Self::default()
                }
            },
            |v| Self::parse(&v.0),
        )
    }

    pub fn store(&self, s: &mut Deck, id: u64) {
        s.work.set(id, serde_json::to_string(self).unwrap(), 0);
        save(s)
    }
}

#[derive(Default)]
pub struct State {
    pub record: Option<(u64, Option<usize>)>,
    pub open: Option<u64>,
    pub error: Option<&'static str>,
    pub selected: usize,
    /// Discord channels to choose from.
    pub channels: Vec<(String, String)>,
    /// The macro at work, its next steps and when they may go on.
    pub running: Option<(u64, Instant)>,
    pub steps: std::collections::VecDeque<Action>,
    pub resume: Option<Instant>,
    pub failed: Option<(u64, Instant, &'static str)>,
}

impl State {
    pub fn close(&mut self) {
        self.open = None;
        self.error = None
    }
}

pub fn select(s: &mut Deck, id: u64) {
    s.folder.selected = 0;
    s.folder.channels = voice::favorites();
    s.work_input = rune::TextEdit::new(&Folder::read(s, id).name)
}

pub fn launch(path: &Path) -> std::io::Result<std::process::Child> {
    if !path.is_absolute() || !path.exists() {
        return Err(std::io::ErrorKind::NotFound.into());
    }
    #[cfg(windows)]
    if path
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("lnk"))
    {
        return std::process::Command::new("explorer.exe").arg(path).spawn();
    }
    #[cfg(target_os = "macos")]
    return std::process::Command::new("open").arg(path).spawn();
    // An entry of the menu is a text that names a program.
    #[cfg(target_os = "linux")]
    if path.extension().is_some_and(|x| x == "desktop") {
        return std::process::Command::new("gio")
            .arg("launch")
            .arg(path)
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    std::process::Command::new(path).spawn()
}

pub fn valid_key((mods, key): (u32, u32)) -> bool {
    mods < 8 && mods & 3 != 0 && matches!(key,37..=40|48..=57|65..=90)
}

#[cfg(windows)]
pub fn send_shortcut((mods, key): (u32, u32)) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    let mut keys = Vec::new();
    for (bit, k) in [(2, VK_CONTROL), (1, VK_MENU), (4, VK_SHIFT)] {
        if mods & bit != 0 {
            keys.push(k)
        }
    }
    keys.push(VIRTUAL_KEY(key as u16));
    let events: Vec<_> = keys
        .iter()
        .chain(keys.iter().rev())
        .enumerate()
        .map(|(i, &k)| {
            let mut flags = if i >= keys.len() {
                KEYEVENTF_KEYUP
            } else {
                KEYBD_EVENT_FLAGS(0)
            };
            if (37..=40).contains(&k.0) {
                flags |= KEYEVENTF_EXTENDEDKEY
            }
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: k,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            }
        })
        .collect();
    // Keep the entire press and reverse release sequence in a single input batch.
    // SAFETY: Windows copies the list before it returns, and the size is that of one entry.
    unsafe { SendInput(&events, std::mem::size_of::<INPUT>() as i32) == events.len() as u32 }
}

#[cfg(not(windows))]
pub fn send_shortcut((mods, key): (u32, u32)) -> bool {
    let mut parts = Vec::new();
    #[cfg(target_os = "macos")]
    let names = ["control down", "option down", "shift down"];
    #[cfg(not(target_os = "macos"))]
    let names = ["ctrl", "alt", "shift"];
    for (bit, name) in [2, 1, 4].into_iter().zip(names) {
        if mods & bit != 0 {
            parts.push(name)
        }
    }
    let letter = char::from_u32(key).unwrap_or_default().to_ascii_lowercase();
    #[cfg(target_os = "macos")]
    let result = {
        let key = match key {
            37..=40 => format!("key code {}", [123, 126, 124, 125][key as usize - 37]),
            _ => format!("keystroke \"{letter}\""),
        };
        std::process::Command::new("osascript")
            .args([
                "-e",
                &format!(
                    "tell application \"System Events\" to {key} using {{{}}}",
                    parts.join(", ")
                ),
            ])
            .spawn()
    };
    #[cfg(not(target_os = "macos"))]
    let result = {
        let key = match key {
            37..=40 => ["Left", "Up", "Right", "Down"][key as usize - 37].into(),
            _ => letter.to_string(),
        };
        parts.push(&key);
        std::process::Command::new("xdotool")
            .args(["key", &parts.join("+")])
            .spawn()
    };
    if let Ok(mut child) = result {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        true
    } else {
        false
    }
}

pub fn run(s: &mut Deck, action: &Action) {
    if s.access.viewer {
        return;
    }
    access::audit(s, "folder action", s.page + 1);
    s.folder.error = None;
    let result = match action {
        Action::YouTubeMusic => {
            s.ytm.launch();
            return;
        }
        Action::Files => platform::launch("Files"),
        Action::Notes => platform::launch("Notes"),
        Action::Calculator => platform::launch("Calc"),
        Action::DiscordMute
        | Action::DiscordDeafen
        | Action::DiscordLeave
        | Action::DiscordJoin(_) => {
            let order = match action {
                Action::DiscordMute => voice::Order::Mute,
                Action::DiscordDeafen => voice::Order::Deafen,
                Action::DiscordJoin(Some(id)) => voice::Order::Join(id),
                Action::DiscordJoin(None) => {
                    s.folder.error = Some(t!("folder-choose-channel-again"));
                    return;
                }
                _ => voice::Order::Leave,
            };
            s.folder.error = s.voice.order(order).err();
            return;
        }
        Action::Level(level) => {
            let device = s.data.channels.iter().find(|c| c.id.starts_with("Output:"));
            let change = device.map(|c| {
                telemetry::Change::Level(c.id.clone(), Some(f32::from(*level).min(100.) / 100.))
            });
            let sent = change.is_some_and(|c| FEED.get().is_some_and(|(_, tx)| tx.send(c).is_ok()));
            if !sent {
                s.folder.error = Some(t!("folder-no-audio"))
            }
            return;
        }
        Action::ObsRecord | Action::ObsStream | Action::ObsMic | Action::ObsScene(_) => {
            let order = match action {
                Action::ObsRecord => links::Order::Record,
                Action::ObsStream => links::Order::Stream,
                Action::ObsScene(name) => links::Order::Scene(name),
                _ => links::Order::Mic,
            };
            s.folder.error = s.links.lock().unwrap().order(order).err();
            return;
        }
        Action::LightsOn | Action::LightsOff => {
            let on = *action == Action::LightsOn;
            s.folder.error = s.links.lock().unwrap().all(on, None).err();
            return;
        }
        // Only a macro waits.
        Action::Wait(_) => return,
        Action::Application(Some(p)) => launch(p),
        Action::Application(None) => {
            s.folder.error = Some(t!("folder-choose-app-again"));
            return;
        }
        other => {
            match other {
                Action::NextScreen | Action::PreviousScreen | Action::HomeScreen => {
                    let len = s.layouts.len();
                    let page = if *other == Action::HomeScreen {
                        0
                    } else {
                        (s.page
                            + if *other == Action::NextScreen {
                                1
                            } else {
                                len - 1
                            })
                            % len
                    };
                    change_screen(s, page);
                    s.swipe.position(page, 0., Some(0.))
                }
                Action::Play => media(input::PLAY),
                Action::NextTrack => media(input::NEXT),
                Action::Mute => media(input::MUTE),
                Action::VolumeUp => media(input::LOUDER),
                Action::VolumeDown => media(input::QUIETER),
                Action::PreviousTrack => media(input::PREVIOUS),
                Action::Stop => media(input::STOP),
                Action::SoundSettings => platform::sound_settings(),
                Action::MicMute | Action::CycleMic | Action::CycleOutput => {
                    let change = if *other == Action::MicMute {
                        let Some(mic) = s.data.channels.iter().find(|c| c.id.starts_with("Input:"))
                        else {
                            s.folder.error = Some(t!("mixer-no-microphone"));
                            return;
                        };
                        telemetry::Change::Level(mic.id.clone(), None)
                    } else {
                        telemetry::Change::Cycle {
                            input: *other == Action::CycleMic,
                            forward: true,
                        }
                    };
                    if FEED.get().is_none_or(|(_, tx)| tx.send(change).is_err()) {
                        s.folder.error = Some(t!("folder-no-audio"));
                        return;
                    }
                }
                Action::Shortcut(chord) => {
                    let Some(c) = chord.filter(|c| valid_key(*c)) else {
                        s.folder.error = Some(t!("folder-record-shortcut"));
                        return;
                    };
                    if !send_shortcut(c) {
                        s.folder.error = Some(t!("folder-shortcut-not-sent"));
                        return;
                    }
                }
                _ => unreachable!(),
            }
            return;
        }
    };
    match result {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(_) => s.folder.error = Some(t!("folder-app-not-opened")),
    }
}

pub fn advance(s: &mut Deck) {
    if s.folder.resume.is_some_and(|at| at > Instant::now()) {
        return;
    }
    s.folder.resume = None;
    while let Some(action) = s.folder.steps.pop_front() {
        if let Action::Wait(seconds) = action {
            let wait = Duration::from_secs(u64::from(seconds));
            s.folder.resume = Some(Instant::now() + wait);
            return;
        }
        run(s, &action);
        // One failed step does not stop the others.
        if let (Some((id, _)), Some(why)) = (s.folder.running, s.folder.error.take()) {
            s.folder.failed = Some((id, Instant::now(), why))
        }
    }
}

/// Continue a macro that waits, and clear old notes.
pub fn tick(s: &mut Deck) {
    advance(s);
    let f = &mut s.folder;
    if f.steps.is_empty() && f.running.is_some_and(|r| r.1.elapsed().as_secs() >= 2) {
        f.running = None
    }
    if f.failed.is_some_and(|v| v.1.elapsed().as_secs() >= 6) {
        f.failed = None
    }
}
