pub use margo_ui_unpack::setup::*;

use super::*;
#[cfg(windows)]
use std::sync::mpsc;
#[cfg(windows)]
use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

pub const NAMES: [&str; 3] = [
    id!("commands-display-mode"),
    id!("commands-screen-before"),
    id!("common-next-screen"),
];

#[cfg(not(windows))]
pub fn initialize(s: &mut Deck) {
    let (keys, block) = profiles::json(0, "shortcuts.json").unwrap_or_default();
    s.setup.keys = keys;
    s.setup.block = block;
    refresh_keys(s)
}

#[cfg(not(windows))]
pub fn local(s: &mut Deck, ev: &rune::KeyEvent) -> bool {
    let Some(key) = chord(ev) else { return false };
    if key.0 & 3 == 0 || commands::reserved(key) {
        return false;
    }
    let Some(i) = s
        .setup
        .keys
        .iter()
        .chain(&s.setup.extra)
        .position(|k| *k == key)
    else {
        return false;
    };
    act(s, i);
    true
}

/// What the shortcut with this number does.
fn act(s: &mut Deck, i: usize) {
    match i {
        0 => {
            if output::requested(s) {
                stop(s)
            } else {
                start(s)
            }
        }
        1 | 2 => {
            let n = s.layouts.len();
            let p = (s.page + if i == 1 { n - 1 } else { 1 }) % n;
            if (2..SETUP).contains(&s.panel) {
                s.panel = p + 2
            }
            select_page(s, p)
        }
        _ => profiles::shortcut(s, i - 3),
    }
}

#[cfg(not(windows))]
static GLOBAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Whether shortcuts also work while another program is in front.
pub fn global() -> bool {
    #[cfg(windows)]
    return true;
    #[cfg(not(windows))]
    GLOBAL.load(std::sync::atomic::Ordering::Relaxed)
}

/// The name that Rune has for a shortcut.
#[cfg(any(not(windows), test))]
pub fn spelled((mods, vk): Chord) -> Option<rune::Shortcut> {
    let mut text = String::new();
    for (bit, name) in [(2, "mod+"), (1, "alt+"), (4, "shift+")] {
        if mods & bit != 0 {
            text += name
        }
    }
    text += &match vk {
        37 => "left".to_owned(),
        38 => "up".into(),
        39 => "right".into(),
        40 => "down".into(),
        48..=57 | 65..=90 => char::from_u32(vk)?.to_ascii_lowercase().to_string(),
        _ => return None,
    };
    text.parse().ok()
}

/// Listens for the shortcuts on the whole system. A Wayland desktop may ask the user first,
/// so this waits on a thread of its own.
#[cfg(not(windows))]
pub fn listen(s: &mut Deck, app: rune::AppHandle<Deck>) {
    use rune::ShortcutError;

    if cfg!(any(test, feature = "testing")) || s.setup.send.is_some() {
        return;
    }
    let (send, orders) = std::sync::mpsc::channel::<Vec<Chord>>();
    let (notify, events) = std::sync::mpsc::channel();
    s.setup.send = Some(send);
    s.setup.events = Some(events);
    std::thread::spawn(move || {
        let mut now: Vec<(Chord, rune::ShortcutId)> = Vec::new();
        while let Ok(mut keys) = orders.recv() {
            while let Ok(newer) = orders.try_recv() {
                keys = newer
            }
            let same = |a: &(Chord, rune::ShortcutId)| keys.contains(&a.0);
            for (_, id) in now.extract_if(.., |a| !same(a)) {
                let _ = app.unregister_shortcut(id);
            }
            for (i, key) in keys.into_iter().enumerate() {
                if key.0 & 3 == 0
                    || crate::commands::reserved(key)
                    || now.iter().any(|n| n.0 == key)
                {
                    continue;
                }
                let Some(shortcut) = spelled(key) else {
                    continue;
                };
                let name = NAMES.get(i).map_or_else(
                    || t!("commands-switch-profile"),
                    |name| language::text(name),
                );
                let id = format!("margo-{}-{}", key.0, key.1);
                let press = move |s: &mut Deck, _: &mut Tx| {
                    // The place in the list may have changed since.
                    let mut all = s.setup.keys.iter().chain(&s.setup.extra);
                    let Some(i) = all.position(|k| *k == key) else {
                        return;
                    };
                    if s.commands.edit.is_some() {
                        shortcuts::heard(s, i)
                    } else if !profiles::busy(s) {
                        act(s, i)
                    }
                };
                let done = loop {
                    let (id, shortcut) = (id.clone(), shortcut.clone());
                    match app.register_shortcut_named(shortcut, id, name, press) {
                        // The windows are not open yet.
                        Err(ShortcutError::NotRunning) => {
                            std::thread::sleep(Duration::from_millis(300))
                        }
                        done => break done,
                    }
                };
                match done {
                    Ok(id) => now.push((key, id)),
                    Err(ShortcutError::Conflict) => {
                        let _ = notify.send(Notice::Conflict(i));
                    }
                    // They still work inside Margo.
                    Err(_) => GLOBAL.store(false, std::sync::atomic::Ordering::Relaxed),
                }
            }
        }
    });
    refresh_keys(s)
}

#[cfg(windows)]
pub fn initialize(s: &mut Deck) {
    let (keys, block) = profiles::json(0, "shortcuts.json").unwrap_or_default();
    let (send, commands) = mpsc::channel::<Vec<Chord>>();
    let (notify, events) = mpsc::channel();
    std::thread::spawn(move || {
        let mut registered = Vec::<bool>::new();
        loop {
            match commands.recv_timeout(Duration::from_millis(32)) {
                Ok(keys) => {
                    // Hotkeys belong to this worker's message queue. Only register explicitly assigned chords.
                    for (i, used) in registered.iter_mut().enumerate() {
                        if *used {
                            // SAFETY: It takes numbers only.
                            unsafe {
                                let _ = UnregisterHotKey(None, i as i32 + 1);
                            }
                            *used = false
                        }
                    }
                    registered.resize(keys.len(), false);
                    for (i, (mods, vk)) in keys.into_iter().enumerate() {
                        if vk == 0 || mods & 3 == 0 || crate::commands::reserved((mods, vk)) {
                            continue;
                        }
                        // SAFETY: Without a window the keys belong to
                        // this thread, which also takes them back.
                        registered[i] = unsafe {
                            RegisterHotKey(
                                None,
                                i as i32 + 1,
                                HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT,
                                vk,
                            )
                        }
                        .is_ok();
                        if !registered[i] {
                            let _ = notify.send(Notice::Conflict(i));
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                Err(_) => {}
            }
            let mut msg = MSG::default();
            // SAFETY: `msg` is alive and has the right type.
            while unsafe { PeekMessageW(&mut msg, None, WM_HOTKEY, WM_HOTKEY, PM_REMOVE) }.as_bool()
            {
                if (1..=registered.len()).contains(&msg.wParam.0) {
                    let _ = notify.send(Notice::Action(msg.wParam.0 - 1));
                }
            }
        }
    });
    s.setup = Setup {
        keys,
        block,
        send: Some(send),
        events: Some(events),
        ..Default::default()
    };
    refresh_keys(s)
}

pub fn store(s: &mut Deck) {
    refresh_keys(s);
    if !cfg!(any(test, feature = "testing"))
        && profiles::write(
            0,
            "shortcuts.json",
            &serde_json::to_vec(&(s.setup.keys, s.setup.block)).unwrap(),
        )
        .is_err()
    {
        s.status = t!("commands-not-saved").into()
    }
}

fn blocked(s: &Deck) -> bool {
    platform::moves_pointer() && s.active && s.displays.len() > 1 && s.selected < s.displays.len()
}

fn inside(d: &rune::Display, p: (i32, i32)) -> bool {
    let [x, y, w, h] = d.native_bounds();
    let (a, b) = (f64::from(p.0), f64::from(p.1));
    a >= x && b >= y && a < x + w && b < y + h
}

pub fn poll(s: &mut Deck, tx: &mut Tx) -> bool {
    let mut changed = false;
    while let Some(event) = s.setup.events.as_ref().and_then(|r| r.try_recv().ok()) {
        changed = true;
        match event {
            Notice::Action(i) if s.commands.edit.is_some() => shortcuts::heard(s, i),
            Notice::Action(_) if profiles::busy(s) => continue,
            Notice::Conflict(i) if i >= 3 => {
                profiles::set_key(s, i - 3, (0, 0));
                s.status = t!("commands-profile-unavailable").into();
            }
            Notice::Action(i) => act(s, i),
            Notice::Conflict(i) => {
                s.status = t!(
                    "commands-shortcut-unavailable",
                    name = language::text(NAMES[i])
                )
                .into();
                s.setup.keys[i] = (0, 0);
                store(s)
            }
        }
    }
    // Elsewhere the system wakes Margo itself.
    if cfg!(windows) && s.setup.keys.iter().chain(&s.setup.extra).any(|k| k.1 != 0) {
        tx.wake_after(Duration::from_millis(40))
    }
    if blocked(s) && s.setup.block {
        // Asking the X server or macOS costs more than asking Windows.
        tx.wake_after(Duration::from_millis(if cfg!(windows) { 8 } else { 16 }));
        // Never confine the desktop to one monitor. Only redirect a pointer inside the active target.
        if let Some(p) = platform::desktop_pointer() {
            let target = &s.displays[s.selected];
            if !inside(target, p) {
                s.setup.last = Some(p)
            } else if let Some(d) = s
                .displays
                .iter()
                .enumerate()
                .find(|(i, _)| *i != s.selected)
                .map(|(_, d)| d)
            {
                let q = s
                    .setup
                    .last
                    .filter(|q| !inside(target, *q) && s.displays.iter().any(|d| inside(d, *q)))
                    .unwrap_or_else(|| {
                        let [x, y, w, h] = d.native_bounds();
                        ((x + w / 2.) as i32, (y + h / 2.) as i32)
                    });
                if !inside(target, q) {
                    platform::put_pointer(q)
                }
            }
        }
    } else {
        s.setup.last = None
    }
    changed
}

/// What the page Displays can turn on and off.
pub fn lines(s: &Deck, k: &Kit) -> Vec<El> {
    let switch = controls::toggle(t!("prefs-block-pointer"), s.setup.block)
        .on_toggle(|s: &mut Deck| {
            if blocked(s) {
                s.setup.block = !s.setup.block;
                store(s)
            }
        })
        .build(k);
    let switch = controls::interactive(switch, !blocked(s)).help(if blocked(s) {
        t!("prefs-block-pointer-on")
    } else {
        t!("prefs-block-pointer-needs")
    });
    let show = controls::toggle(t!("prefs-display-mode"), output::requested(s))
        .on_toggle(startup::toggle_output)
        .build(k)
        .key("display-mode");
    vec![
        also(
            setting(
                t!("prefs-display-mode"),
                &format!("{} {}", t!("prefs-display-mode-help"), commands::hint(s, 3)),
                controls::interactive(show, s.displays.is_empty()),
            ),
            t!("prefs-display-mode-words"),
        ),
        also(
            setting(
                t!("prefs-block-pointer"),
                if blocked(s) {
                    t!("prefs-block-pointer-help")
                } else if platform::moves_pointer() {
                    t!("prefs-block-pointer-requires")
                } else {
                    t!("prefs-block-pointer-wayland")
                },
                switch,
            ),
            t!("prefs-block-pointer-words"),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shortcut_has_a_name_in_rune() {
        for vk in (37..=40).chain(48..=57).chain(65..=90) {
            for mods in [1, 2, 3, 5, 6, 7] {
                let s = spelled((mods, vk)).unwrap();
                assert!(s.require_modifier().is_ok())
            }
        }
        assert!(spelled((2, 0)).is_none());
        assert_ne!(spelled((2, 65)), spelled((3, 65)));
    }
}
