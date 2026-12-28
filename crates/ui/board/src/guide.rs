//! The first start: choose a display, a look and widgets to begin with. The ready-made
//! layouts are also offered on every empty screen.
pub use margo_ui_tasks::guide::*;

use super::*;

/// Kind, mode and place of each widget.
pub type Plan = &'static [(usize, u8, [i32; 4])];

/// A screen to begin with.
pub struct Ready {
    pub name: &'static str,
    pub help: &'static str,
    /// The slug of its theme. An empty one stands for Original.
    pub theme: &'static str,
    pub plan: Plan,
}

impl Ready {
    pub fn theme(&self) -> Option<themes::Theme> {
        (!self.theme.is_empty()).then(|| themes::Theme::called(self.theme))
    }
}

pub const READY: [Ready; 5] = [
    Ready {
        name: id!("guide-gaming"),
        help: id!("guide-gaming-help"),
        theme: "neptune",
        plan: &[
            (kinds::GAME, 0, [0, 0, 14, 12]),
            (kinds::DISCORD, 0, [14, 0, 13, 12]),
            (kinds::RESOURCE_TRENDS, 0, [27, 0, 11, 12]),
            (kinds::BATTERIES, 0, [38, 0, 10, 6]),
            (kinds::CLOCK_FACE, 0, [38, 6, 10, 6]),
        ],
    },
    Ready {
        name: id!("guide-work"),
        help: id!("guide-work-help"),
        theme: "horizon",
        plan: &[
            (kinds::EVENTS, 0, [0, 0, 16, 12]),
            // The sun of the theme shows between these.
            (kinds::WEATHER, 0, [35, 0, 13, 6]),
            (kinds::CHECKLIST, 0, [16, 6, 12, 6]),
            (kinds::TIMERS, 0, [28, 6, 20, 6]),
        ],
    },
    Ready {
        name: id!("guide-music"),
        help: id!("guide-music-help"),
        theme: "cassette",
        plan: &[
            (kinds::MUSIC, 1, [0, 0, 20, 12]),
            (kinds::LYRICS, 0, [20, 0, 16, 12]),
            (kinds::LIGHTS, 0, [36, 0, 12, 12]),
        ],
    },
    Ready {
        name: id!("guide-streaming"),
        help: id!("guide-streaming-help"),
        theme: "night-market",
        plan: &[
            (kinds::OBS, 0, [0, 0, 15, 12]),
            (kinds::DISCORD, 0, [15, 0, 12, 12]),
            (kinds::MACRO, 0, [27, 0, 9, 12]),
            (kinds::LIGHTS, 0, [36, 0, 12, 12]),
        ],
    },
    Ready {
        name: id!("guide-tasks"),
        help: id!("guide-tasks-help"),
        theme: "",
        plan: &[
            (kinds::APP_DETAILS, 0, [0, 0, 26, 12]),
            (kinds::SHARES, 0, [26, 0, 22, 6]),
            (kinds::BUSIEST, 0, [26, 6, 7, 6]),
            (kinds::STUCK, 0, [33, 6, 7, 6]),
            (kinds::APP_ICONS, 0, [40, 6, 8, 6]),
        ],
    },
];

pub fn widgets(plan: Plan) -> Vec<layout::Widget> {
    plan.iter()
        .map(|&(kind, mode, [x, y, w, h])| {
            let mut r = layout::placed(kind, x, y, w, h);
            r.mode = mode;
            r
        })
        .collect()
}

/// Fill the open screen and name it, unless it has a name.
pub fn fill(s: &mut Deck, i: usize) {
    let p = s.page;
    s.layouts[p] = widgets(READY[i].plan);
    // It brings its theme, unless the screen has one.
    if let Some(theme) = READY[i].theme() {
        s.looks.entry(s.names[p]).or_insert(theme);
    }
    layout::follow(s);
    if s.sidebar.titles.len() < s.layouts.len() {
        s.sidebar.titles.resize(s.layouts.len(), String::new())
    }
    if s.sidebar.titles[p].is_empty() {
        s.sidebar.titles[p] = language::text(READY[i].name).into()
    }
    save(s);
    let failed = std::mem::take(&mut s.status);
    layout::select(s, 0);
    s.status = failed
}

/// Buttons for a screen without widgets.
pub fn offer(k: &Kit) -> El {
    let mut line = row()
        .center_y()
        .gap(8.)
        .child(muted(t!("guide-start-with")));
    for (i, ready) in READY.iter().enumerate() {
        line = line.child(
            controls::action(k, language::text(ready.name), move |s| fill(s, i))
                .key(format!("layout-{i}"))
                .help(language::text(ready.help)),
        )
    }
    let others = controls::action(k, t!("prefs-others"), |s| s.panel = GALLERY);
    line.child(others.key("layout-others"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_made_layouts_fit_the_grid() {
        for Ready { name, plan, .. } in READY {
            let list = widgets(plan);
            for (i, r) in list.iter().enumerate() {
                let most = [r.max_width(), r.max_height()];
                let size = [r.w, r.h];
                assert!(layout::fits(&list, i), "{name} {i}: {size:?} of {most:?}")
            }
            let covered: i32 = plan.iter().map(|p| p.2[2] * p.2[3]).sum();
            assert!(covered * 4 > 48 * 12 * 3, "{name} leaves gaps");
        }
    }
}
