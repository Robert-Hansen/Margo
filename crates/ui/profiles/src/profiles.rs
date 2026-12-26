mod manage;
mod rules;
mod scenes;
mod switching;

pub use manage::*;
pub use margo_ui_unpack::profiles::*;
pub use rules::*;
pub use scenes::*;
pub use switching::*;

use super::*;
use rune_kit::ComboboxOption as OptionRow;
use std::io;

const MODES: [MatchMode; 5] = [
    MatchMode::Contains,
    MatchMode::Starts,
    MatchMode::Ends,
    MatchMode::Exact,
    MatchMode::Regex,
];

pub fn set_key(s: &mut Deck, i: usize, key: Key) {
    let mut b = s.profiles.book.clone();
    if i == 0 {
        b.auto_key = key
    } else if let Some(p) = b.profiles.get_mut(i - 1) {
        p.key = key
    } else {
        return;
    }
    if commit(s, b) {
        setup::refresh_keys(s)
    }
}

pub fn sidebar(s: &Deck, k: &Kit, layer: &mut Vec<El>) -> El {
    let m = &s.profiles;
    let mut list = options(m);
    list.insert(0, OptionRow::new("auto", t!("common-automatic")));
    let id = m.current.to_string();
    let picker = controls::select("profiles", &m.menu, &list, |s: &mut Deck| {
        &mut s.profiles.menu
    })
    .label(t!("profiles-active"))
    .width(162.)
    .menu_width(218.)
    .current(Some(&id))
    .search_placeholder(t!("profiles-find"))
    .on_choose(|s, id, _| {
        if id == "auto" {
            shortcut(s, 0)
        } else if let Ok(i) = id.parse::<usize>() {
            shortcut(s, i + 1)
        }
    })
    .build_select(s, k, layer);
    row()
        .w_full()
        .center_y()
        .gap(6.)
        .mb(8.)
        .child(picker.help(if m.book.manual.is_some() {
            t!("profiles-chosen-by-you")
        } else {
            t!("profiles-chosen-by-margo")
        }))
        .child(
            controls::icon_button(t!("profiles-manage"), "setup", ui(0.9))
                .size(32., 32.)
                .key("manage-profiles")
                .on_press(|s: &mut Deck| {
                    s.panel = PROFILES;
                    s.profiles.last = None
                }),
        )
}

/// The profile in use, and what can be done with it.
pub fn overview(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let m = &s.profiles;
    let b = &m.book;
    let p = &b.profiles[m.current];
    let auto = b.manual.is_none();

    use rune_kit::MenuItem;

    let actions = controls::menu(
        s,
        k,
        "manage-current",
        t!("profiles-actions"),
        None,
        m.actions,
        |s| s.profiles.actions = true,
    )
    .item(
        MenuItem::new(t!("common-rename")).on_select(|s: &mut Deck| {
            s.profiles.actions = false;
            begin(s, Action::Rename)
        }),
    )
    .item(
        MenuItem::new(t!("common-duplicate")).on_select(|s: &mut Deck| {
            s.profiles.actions = false;
            begin(s, Action::Copy)
        }),
    )
    .separator()
    .item(
        MenuItem::new(t!("profiles-import")).on_select_tx(|s: &mut Deck, tx: &mut Tx| {
            s.profiles.actions = false;
            unpack::choose(s, tx)
        }),
    )
    .item(
        MenuItem::new(t!("profiles-export")).on_select_tx(|s: &mut Deck, tx: &mut Tx| {
            s.profiles.actions = false;
            pack::save(s, tx, pack::What::Profile)
        }),
    );
    let actions = if can_delete(s) {
        actions.separator().item(
            MenuItem::new(t!("profiles-delete"))
                .danger(true)
                .on_select(request_delete),
        )
    } else {
        actions
    };
    let actions = actions
        .on_close(|s: &mut Deck| s.profiles.actions = false)
        .build(k, layer);
    let mode = controls::toggle(t!("profiles-automatic-switching"), auto)
        .on_toggle(|s: &mut Deck| {
            shortcut(
                s,
                if s.profiles.book.manual.is_some() {
                    0
                } else {
                    s.profiles.current + 1
                },
            )
        })
        .build(k)
        .clickable();
    let mut rows = vec![also(
        setting(
            t!("profiles-automatic-switching"),
            if auto {
                t!("profiles-automatic-on-help")
            } else {
                t!("profiles-automatic-off-help")
            },
            mode,
        ),
        t!("profiles-automatic-words"),
    )];
    if auto && !b.rules.is_empty() {
        let labels = [
            t!("profiles-no-delay").into(),
            t!("common-seconds", count = 1),
            t!("common-seconds", count = 2),
            t!("common-seconds", count = 5),
            t!("common-seconds", count = 10),
        ];
        let mut menu = controls::menu(
            s,
            k,
            "switch-delay",
            t!("profiles-delay"),
            Some(&*labels[b.delay]),
            m.delay_open,
            |s| s.profiles.delay_open = true,
        );
        for (i, t) in labels.iter().enumerate() {
            menu = menu.item(MenuItem::new(t.clone()).on_select(move |s: &mut Deck| {
                s.profiles.delay_open = false;
                let mut b = s.profiles.book.clone();
                b.delay = i;
                commit(s, b);
            }))
        }
        rows.push(setting(
            t!("profiles-delay"),
            "",
            menu.on_close(|s: &mut Deck| s.profiles.delay_open = false)
                .build(k, layer),
        ))
    }
    let count = s.layouts.len();
    col()
        .w(w)
        .gap(14.)
        .key(OVERVIEW)
        .child(findable(
            row()
                .w_full()
                .h(54.)
                .center_y()
                .gap(10.)
                .child(
                    col()
                        .gap(3.)
                        .child(
                            label(&p.name, 18., ui(0.98))
                                .max_w(w - 208.)
                                .truncate_fade()
                                .help_when_truncated(p.name.clone()),
                        )
                        .child(muted(format!(
                            "{}{}",
                            t!("themes-screens", count = count),
                            if m.current == 0 {
                                t!("profiles-default-profile")
                            } else {
                                ""
                            }
                        ))),
                )
                .child(el().grow(1.))
                .child(controls::action(k, t!("profiles-new"), |s| {
                    begin(s, Action::New)
                }))
                .child(actions),
            t!("common-profiles"),
            t!("profiles-words"),
        ))
        .child(group(w, rows))
}

/// The key of `overview`, which is folded away at first.
pub const OVERVIEW: &str = "all-profiles";

/// Profiles for films, without rules.
#[cfg(debug_assertions)]
pub fn show(s: &mut Deck, names: &[String]) {
    let list = names.iter().enumerate().map(|(i, name)| Profile {
        id: i as u64,
        name: name.clone(),
        key: (0, 0),
    });
    s.profiles.book.profiles = list.collect()
}

#[cfg(test)]
mod tests;
