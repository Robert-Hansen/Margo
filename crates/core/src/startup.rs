use super::*;
use rune::{LoginItemStatus as Login, Tray, TrayItem};

#[derive(Default)]
pub struct Startup {
    pub window: window_memory::Memory,
    pub tray: Option<Tray>,
    pub menu: Vec<TrayItem>,
    pub minimized: bool,
    pub close_to_tray: bool,
    pub login: Option<Login>,
    pub busy: bool,
}

pub fn menu(s: &Deck) -> Vec<TrayItem> {
    if s.access.viewer {
        return vec![
            TrayItem::action("open", t!("window-open")),
            TrayItem::action("hide", t!("window-hide")),
            TrayItem::submenu(
                t!("common-screens"),
                s.names.iter().enumerate().map(|(i, id)| {
                    TrayItem::check(
                        format!("screen:{}:{id}", s.profile),
                        display_name(s, i),
                        i == s.page,
                    )
                }),
            ),
            TrayItem::action("quit", t!("window-quit")),
        ];
    }
    let mut profiles = vec![
        TrayItem::check(
            "automatic",
            t!("profiles-automatic-switching"),
            s.profiles.automatic(),
        ),
        TrayItem::Separator,
    ];
    profiles.extend(
        s.profiles
            .choices()
            .map(|(id, name)| TrayItem::check(format!("profile:{id}"), name, id == s.profile)),
    );
    let screens = s.names.iter().enumerate().map(|(i, id)| {
        TrayItem::check(
            format!("screen:{}:{id}", s.profile),
            display_name(s, i),
            i == s.page,
        )
    });
    vec![
        TrayItem::action("open", t!("window-open")),
        TrayItem::action("hide", t!("window-hide")),
        TrayItem::Separator,
        TrayItem::submenu(t!("common-profiles"), profiles),
        TrayItem::submenu(t!("common-screens"), screens),
        TrayItem::action("overlay", t!("window-toggle-overlay")),
        TrayItem::Separator,
        TrayItem::action("quit", t!("window-quit")),
    ]
}

pub fn refresh_menu(s: &mut Deck) {
    if s.setup.startup.tray.is_none() {
        return;
    }
    let items = menu(s);
    let state = &mut s.setup.startup;
    if state.menu != items
        && let Some(tray) = &state.tray
    {
        tray.set_menu(items.clone());
        state.menu = items;
    }
}

impl Startup {
    pub fn show_icon(&self, icon: rune::TrayIcon) {
        if let Some(tray) = &self.tray {
            let _ = tray.set_icon(icon);
        }
    }

    pub fn ready(&self) -> bool {
        self.tray
            .as_ref()
            .is_some_and(|t| t.host_shown() == Some(true))
    }

    pub fn hide_on_minimize(&self) -> bool {
        self.minimized && self.ready()
    }

    pub fn hide_on_close(&self) -> bool {
        self.close_to_tray && self.ready()
    }
}
