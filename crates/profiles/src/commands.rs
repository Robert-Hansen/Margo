use super::*;

pub type Binding = (u32, u32);

/// The name of an action. The list has its id in `locales`.
pub fn name(i: usize) -> &'static str {
    language::text(ACTIONS[i].0)
}

pub const ACTIONS: &[(&str, Binding)] = &[
    (id!("commands-open-palette"), (2, 75)),
    (id!("commands-open-shortcuts"), (2, 191)),
    (id!("commands-create-screen"), (2, 78)),
    (id!("commands-toggle-overlay"), (2, 79)),
    (id!("commands-open-library"), (2, 76)),
    (id!("commands-save-layout"), (2, 83)),
    (id!("commands-undo"), (2, 90)),
    (id!("commands-toggle-light"), (6, 84)),
    (id!("commands-export-backup"), (0, 0)),
    (id!("commands-export-screen"), (0, 0)),
    (id!("commands-rename-screen"), (0, 0)),
    (id!("commands-duplicate-screen"), (6, 68)),
    (id!("commands-identify"), (0, 0)),
    (id!("commands-move-screen"), (0, 0)),
    (id!("commands-move-widget"), (0, 0)),
    (id!("commands-go-displays"), (2, 68)),
    (id!("commands-go-appearance"), (2, 69)),
    (id!("commands-open-preferences"), (2, 188)),
    (id!("commands-open-profiles"), (0, 0)),
    (id!("commands-open-setup"), (0, 0)),
    (id!("commands-previous-screen"), (2, 37)),
    (id!("commands-next-screen"), (2, 39)),
    (id!("commands-import"), (0, 0)),
    (id!("commands-remove-screen"), (0, 0)),
    (id!("commands-duplicate-widget"), (0, 0)),
    (id!("commands-widget-settings"), (0, 0)),
    (id!("commands-automatic-profiles"), (0, 0)),
    (id!("commands-open-connections"), (0, 0)),
    (id!("commands-open-themes"), (0, 0)),
];

/// Something that can have a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// One of `ACTIONS`, while Margo is in front.
    Action(usize),
    /// Works everywhere. The numbers go through the keys of `Setup`, then those of profiles.
    Global(usize),
}

/// New keys for a slot, before they are saved.
#[derive(Clone, Copy)]
pub struct Edit {
    pub slot: Slot,
    pub keys: Option<Binding>,
    /// What was pressed last cannot be a shortcut.
    pub unfit: bool,
}

#[derive(Default)]
pub struct State {
    pub mode: Option<Mode>,
    pub query: rune::TextEdit,
    pub index: usize,
    pub bindings: Vec<Binding>,
    /// The keys that somebody is choosing.
    pub edit: Option<Edit>,
    /// The open tab of the page Shortcuts, and whether it shows actions without keys.
    pub tab: usize,
    pub unfolded: bool,
    /// What the search of that page looks for, in all its tabs.
    pub search: rune::TextEdit,
    pub history: Vec<String>,
    pub clicks: [u8; 32],
    pub positions: Vec<(usize, String)>,
}

#[derive(Clone, Copy)]
pub enum Mode {
    Palette,
    Screen(usize),
    Widget(usize),
}

impl State {
    pub fn load() -> Self {
        let bindings = if profiles::stored() {
            profiles::json::<Vec<Binding>>(0, "bindings.json")
                // Commands that are newer than the file have no keys yet.
                .map(|mut v| {
                    v.resize(v.len().max(ACTIONS.len()), (0, 0));
                    v
                })
                .filter(|v| {
                    v.len() == ACTIONS.len()
                        && v.iter().enumerate().all(|(i, &key)| {
                            if matches!(i, 5 | 6) {
                                key == ACTIONS[i].1
                            } else {
                                key == (0, 0)
                                    || key.0 & 3 != 0 && !reserved(key) && !v[..i].contains(&key)
                            }
                        })
                })
        } else {
            None
        };
        Self {
            bindings: bindings.unwrap_or_else(|| ACTIONS.iter().map(|v| v.1).collect()),
            ..Default::default()
        }
    }

    pub fn open(&self) -> bool {
        self.mode.is_some()
    }

    pub fn close(&mut self) {
        self.mode = None;
        self.edit = None
    }

    pub fn show(&mut self, m: Mode) {
        self.close();
        self.mode = Some(m);
        self.index = 0;
        self.query = rune::TextEdit::new("")
    }

    pub fn binding(&self, i: usize) -> Binding {
        self.bindings.get(i).copied().unwrap_or(ACTIONS[i].1)
    }
}

/// Keys that never become a shortcut, because every program uses them the same way.
pub fn reserved(key: Binding) -> bool {
    kept(key, cfg!(target_os = "macos"))
}

fn kept((m, k): Binding, mac: bool) -> bool {
    // The menus of macOS: hide, minimize and quit, and with Option hide the others.
    mac && (m == 2 && matches!(k, 72 | 77 | 81) || m == 3 && k == 72)
        || m == 2
            && (matches!(k, 67 | 86 | 88 | 90 | 65 | 87 | 84 | 80 | 83) || (49..=57).contains(&k))
        || m == 6 && matches!(k, 80 | 90)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menus_of_macos_keep_their_keys() {
        for key in [(2, 72), (2, 77), (2, 81), (3, 72)] {
            assert!(kept(key, true) && !kept(key, false), "{key:?}")
        }
        for mac in [true, false] {
            assert!(kept((2, 67), mac) && !kept((2, 74), mac));
            // Nothing that has keys from the start may lose them.
            let usual = ACTIONS.iter().map(|a| a.1).filter(|k| k.1 != 0);
            let lost: Vec<_> = usual.filter(|&k| kept(k, mac)).collect();
            assert_eq!(lost, [(2, 83), (2, 90)])
        }
    }
}
