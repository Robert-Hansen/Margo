//! The last copied texts. This is off until the user turns it on, stays in memory only,
//! and leaves out what a password manager marks as private.
pub use margo_ui_kit::clipboard::*;

use super::*;
use std::{collections::VecDeque, sync::Mutex};

const LIMIT: usize = 20;
/// Longer texts are not kept.
const LONGEST: usize = 100_000;
const TOUCH: f32 = 68.;

pub struct Store {
    pub on: bool,
    /// The version of the clipboard that was looked at last.
    pub seen: Option<u32>,
    pub items: VecDeque<(Instant, String)>,
    pub note: Option<(Instant, String)>,
}

pub static STORE: Mutex<Store> = Mutex::new(Store {
    on: false,
    seen: None,
    items: VecDeque::new(),
    note: None,
});

impl Store {
    pub fn add(&mut self, text: String) {
        if text.trim().is_empty() || text.len() > LONGEST {
            return;
        }
        self.items.retain(|i| i.1 != text);
        self.items.push_front((Instant::now(), text));
        self.items.truncate(LIMIT)
    }
}

fn enabled(s: &Deck, id: u64) -> bool {
    s.work.config(id).is_some_and(|v| v.1 == 1)
}

fn enable(s: &mut Deck, id: u64, on: bool) {
    s.work.set(id, String::new(), on as u8);
    s.work.save();
    watch(s)
}

/// Start or stop looking, depending on what the widgets are set to.
pub fn watch(s: &Deck) {
    if shows::on() {
        return;
    }
    let on = !s.access.viewer
        && s.layouts
            .iter()
            .flatten()
            .any(|r| r.kind == KIND && enabled(s, r.id));
    let mut store = STORE.lock().unwrap();
    if store.on == on {
        return;
    }
    store.on = on;
    store.seen = None;
    if !on {
        store.items.clear()
    } else if !cfg!(any(test, feature = "testing")) {
        std::thread::spawn(system::follow);
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use windows::{
        Win32::{
            Foundation::HGLOBAL,
            System::{DataExchange::*, Memory::*},
        },
        core::{PCWSTR, w},
    };

    const TEXT: u32 = 13;

    pub fn follow() {
        loop {
            std::thread::sleep(Duration::from_millis(400));
            // SAFETY: It takes nothing and only answers a number.
            let now = unsafe { GetClipboardSequenceNumber() };
            {
                let mut store = STORE.lock().unwrap();
                if !store.on {
                    return;
                }
                // What was copied before this was turned on stays private.
                let old = store.seen.replace(now);
                if old.is_none_or(|n| n == now) {
                    continue;
                }
            }
            if let Some(text) = read() {
                let mut store = STORE.lock().unwrap();
                if store.on {
                    store.add(text)
                }
            }
        }
    }

    fn private() -> bool {
        // SAFETY: `read` has the clipboard open, so the block stays. It is locked,
        // checked and large enough before the four bytes are read.
        unsafe {
            let marked =
                |name: PCWSTR| IsClipboardFormatAvailable(RegisterClipboardFormatW(name)).is_ok();
            if marked(w!("ExcludeClipboardContentFromMonitorProcessing"))
                || marked(w!("Clipboard Viewer Ignore"))
            {
                return true;
            }
            let format = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
            let Ok(data) = GetClipboardData(format) else {
                return false;
            };
            let block = HGLOBAL(data.0);
            let at = GlobalLock(block).cast::<u32>();
            let forbidden = !at.is_null() && GlobalSize(block) >= 4 && at.read_unaligned() == 0;
            let _ = GlobalUnlock(block);
            forbidden
        }
    }

    fn read() -> Option<String> {
        let _open = Open::new(None)?;
        if private() {
            return None;
        }
        // SAFETY: The clipboard is open, so the block stays. It is locked while `all` is
        // in use, which is no longer than the block.
        unsafe {
            let block = HGLOBAL(GetClipboardData(TEXT).ok()?.0);
            let at = GlobalLock(block).cast::<u16>();
            if at.is_null() {
                return None;
            }
            let all = std::slice::from_raw_parts(at, GlobalSize(block) / 2);
            let end = all.iter().position(|c| *c == 0).unwrap_or(all.len());
            let text = (end <= LONGEST).then(|| String::from_utf16_lossy(&all[..end]));
            let _ = GlobalUnlock(block);
            text
        }
    }
}

#[cfg(not(windows))]
mod system {
    use super::*;
    use crate::unix;
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};

    pub fn follow() {
        loop {
            std::thread::sleep(Duration::from_millis(1500));
            let text = unix::copied().filter(|t| t.len() <= LONGEST);
            // There is no count of the changes here, so the text itself has to tell.
            let hash = BuildHasherDefault::<DefaultHasher>::default();
            let now = hash.hash_one(&text) as u32;
            {
                let mut store = STORE.lock().unwrap();
                if !store.on {
                    return;
                }
                // What was copied before this was turned on stays private.
                let old = store.seen.replace(now);
                if old.is_none_or(|n| n == now) {
                    continue;
                }
            }
            if let Some(text) = text
                && !unix::secret()
            {
                let mut store = STORE.lock().unwrap();
                if store.on {
                    store.add(text)
                }
            }
        }
    }
}

const EXAMPLES: [&str; 3] = [
    "https://example.com/holiday-photos",
    "Meet at the station, 18:30",
    "Milk, bread, coffee",
];

/// Made up copies, for films. The real clipboard is not read.
#[cfg(debug_assertions)]
pub fn show(s: &Deck, id: u64) {
    s.work.set(id, String::new(), 1);
    let mut store = STORE.lock().unwrap();
    store.on = true;
    store.items = EXAMPLES.map(|t| (Instant::now(), t.to_string())).into()
}

fn again(text: &str) {
    let done = write(text);
    let mut store = STORE.lock().unwrap();
    if done {
        store.add(text.into())
    }
    let note = if done {
        t!("clipboard-copied-help", key = setup::MOD)
    } else {
        t!("clipboard-not-copied").into()
    };
    store.note = Some((Instant::now(), note))
}

fn ago(at: Instant) -> String {
    match at.elapsed().as_secs() / 60 {
        0 => t!("common-now").into(),
        n if n < 60 => t!("common-minutes-short", count = n),
        n => t!("common-hours-short", count = n / 60),
    }
}

fn button(glyph: &str, name: &str, u: f32) -> El {
    el().size(TOUCH * u, TOUCH * u)
        .center()
        .radius(15. * u)
        .fill(ink(0.29))
        .child(icons::symbol(glyph, 28. * u, ink(0.96)))
        .label(name.to_string())
}

pub fn draw(s: &Deck, id: u64, w: f32, h: f32, preview: bool) -> El {
    let u = (w / 330.).min(h / 238.).min(1.35);
    let inner = w - 20. * u;
    let show = |node: El, key: String, act: Box<dyn Fn(&mut Deck)>| {
        if preview {
            node
        } else {
            gesture(node, u, move |s| act(s)).key(key)
        }
    };
    if !preview && !enabled(s, id) {
        return col()
            .size(w, h)
            .center()
            .gap(11. * u)
            .child(fitted(t!("clipboard-off"), 24. * u, w - 16. * u, ink(1.)))
            .child(fitted(
                t!("clipboard-off-help"),
                18. * u,
                w - 16. * u,
                ink(0.84),
            ))
            .child(fitted(
                t!("clipboard-private"),
                18. * u,
                w - 16. * u,
                ink(0.84),
            ))
            .child(show(
                el().size(200. * u, TOUCH * u)
                    .center()
                    .radius(18. * u)
                    .fill(blue())
                    .child(label(
                        t!("clipboard-turn-on"),
                        23. * u,
                        themes::over(blue()),
                    ))
                    .label(t!("clipboard-turn-on-long")),
                format!("clip-on-{id}"),
                Box::new(move |s| enable(s, id, true)),
            ));
    }
    let store = STORE.lock().unwrap();
    let sample;
    // Real copies never show up in the editor or its screenshots.
    let items = if preview {
        let now = Instant::now();
        sample = EXAMPLES.map(|t| (now, t.to_string())).into();
        &sample
    } else {
        &store.items
    };
    let recent = store
        .note
        .as_ref()
        .filter(|n| n.0.elapsed() < Duration::from_secs(4));
    let note = recent.map_or(t!("clipboard-title"), |n| n.1.as_str());
    let copied = recent.filter(|n| n.1 == t!("clipboard-copied-help", key = setup::MOD));
    let head = row()
        .size(inner, TOUCH * u)
        .center_y()
        .gap(7. * u)
        .children(copied.map(|n| flair::ticked(n.0, 26. * u, tint(s))))
        .child(
            label(note, 21. * u, tint(s))
                .max_w(inner - 150. * u)
                .truncate_fade(),
        )
        .child(el().grow(1.))
        .child(if preview {
            button("trash", t!("clipboard-clear"), u)
        } else {
            let hint = |_: &mut Deck| {
                STORE.lock().unwrap().note =
                    Some((Instant::now(), t!("common-hold-to-clear").into()));
            };
            flair::hold(
                gesture(button("trash", t!("clipboard-hold-to-clear"), u), u, hint),
                &format!("clip-clear-{id}"),
                15. * u,
                |_| {
                    let mut store = STORE.lock().unwrap();
                    store.items.clear();
                    store.note = Some((Instant::now(), t!("clipboard-cleared").into()));
                },
            )
        })
        .child(show(
            button("close", t!("clipboard-turn-off"), u),
            format!("clip-off-{id}"),
            Box::new(move |s| enable(s, id, false)),
        ));
    let gap = 6. * u;
    let room = h - 8. * u - TOUCH * u - gap;
    let shown = if preview {
        ((room + gap) / (TOUCH * u + gap)).floor().max(1.) as usize
    } else {
        items.len()
    };
    let mut list = col();
    if items.is_empty() {
        list = list.child(label(t!("clipboard-empty"), 20. * u, ink(0.84)).py(14. * u))
    }
    for (i, (at, text)) in items.iter().take(shown).enumerate() {
        let short: String = text.chars().take(200).collect();
        let short = short.split_whitespace().collect::<Vec<_>>().join(" ");
        let full = text.clone();
        let face = row()
            .size(inner, TOUCH * u)
            .center_y()
            .px(16. * u)
            .gap(12. * u)
            .radius(16. * u)
            .fill(ink(0.25))
            .child(
                label(&short, 21. * u, ink(1.))
                    .max_w(inner - 110. * u)
                    .truncate_fade(),
            )
            .child(el().grow(1.))
            .child(label(ago(*at), 16. * u, ink(0.74)))
            .label(t!("clipboard-again", text = short));
        if preview {
            list = list.child(face.mb(gap));
            continue;
        }
        let gone = text.clone();
        let swipe = flair::Swipe {
            key: format!("clip-{id}-{i}"),
            size: [inner, TOUCH * u],
            radius: 16. * u,
            u,
            fold: flair::Fold::Up,
            gap,
            screens: true,
        };
        list = list.child(swipe.row(
            face,
            Some(Box::new(move |_| again(&full))),
            &short,
            move |_| STORE.lock().unwrap().items.retain(|i| i.1 != gone),
        ))
    }
    col()
        .size(w, h)
        .center()
        .child(
            col()
                .size(inner, h - 8. * u)
                .gap(gap)
                .child(head)
                .child(if preview {
                    list
                } else {
                    col()
                        .size(inner, room)
                        .key(format!("clip-list-{id}"))
                        .scroll(rune::ScrollSpec::default())
                        .scroll_edge_fade(30. * u)
                        .child(list)
                }),
        )
}

pub fn settings(s: &Deck, id: u64, k: &Kit) -> El {
    setting(
        t!("widgets-clipboard"),
        t!("clipboard-help"),
        controls::toggle(t!("widgets-clipboard"), enabled(s, id))
            .on_toggle(move |s: &mut Deck| {
                let on = !enabled(s, id);
                enable(s, id, on);
                access::audit(s, "clipboard history", on);
                save(s)
            })
            .build(k)
            .key("clip-toggle"),
    )
}
