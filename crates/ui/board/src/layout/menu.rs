//! The menu of a widget and its settings.
use super::*;

pub fn menu(s: &Deck, frame: El, k: &Kit, layer: &mut Vec<El>) -> El {
    use rune_kit::MenuItem;

    let Some((target, point)) = s.edit.menu else {
        return frame;
    };
    let mut menu = rune_kit::context_menu(
        "widget-actions",
        el().size(1., 1.).absolute(point.x, point.y),
        Some(point),
    )
    .focus_return(match target {
        Target::Screen(p) => screens::row_key(s, p),
        Target::Library(kind) => card_key(s, kind),
        Target::Placed(i) => cover_key(s, s.page, i),
    })
    .label(if matches!(target, Target::Screen(_)) {
        t!("screens-actions")
    } else {
        t!("editor-widget-actions")
    });
    match target {
        Target::Screen(p) => {
            menu = menu
                .item(
                    MenuItem::new(t!("commands-rename-screen"))
                        .shortcut(commands::hint(s, 10))
                        .on_select(move |s: &mut Deck| {
                            s.edit.menu = None;
                            screens::begin(s, p)
                        }),
                )
                .item(
                    MenuItem::new(t!("commands-duplicate-screen"))
                        .shortcut(commands::hint(s, 11))
                        .on_select_tx(move |s: &mut Deck, tx: &mut Tx| {
                            s.edit.menu = None;
                            screens::duplicate(s, p, tx)
                        }),
                )
                .item(
                    MenuItem::new(t!("commands-move-screen"))
                        .shortcut(commands::hint(s, 13))
                        .on_select_tx(move |s: &mut Deck, tx| commands::move_screen(s, p, tx)),
                )
                .item(
                    MenuItem::new(t!("commands-export-screen"))
                        .shortcut(commands::hint(s, 9))
                        .on_select_tx(move |s: &mut Deck, tx: &mut Tx| {
                            s.edit.menu = None;
                            pack::save(s, tx, pack::What::Screens(vec![(s.profile, p)]))
                        }),
                );
            if !s.layouts[p].is_empty() {
                menu = menu.separator().item(
                    MenuItem::new(if s.names[p] < 3 {
                        t!("screens-reset")
                    } else {
                        t!("screens-clear")
                    })
                    .on_select(move |s: &mut Deck| {
                        s.panel = p + 2;
                        select_page(s, p);
                        commit(s, preset(s.names[p], &DEFAULT, true), 0);
                    }),
                );
            }
            if s.layouts.len() > 1 {
                menu = menu.separator().item(
                    MenuItem::new(t!("commands-remove-screen"))
                        .shortcut(commands::hint(s, 23))
                        .danger(true)
                        .on_select(move |s: &mut Deck| {
                            s.edit.menu = None;
                            confirm_remove(s, p)
                        }),
                )
            }
        }
        Target::Placed(i) => {
            let Some(_) = s.layouts[s.page].get(i) else {
                return frame;
            };

            {
                menu = menu.item(
                    MenuItem::new(t!("editor-widget-settings"))
                        .shortcut(commands::hint(s, 25))
                        .on_select(move |s: &mut Deck| {
                            s.panel = s.page + 2;
                            select(s, i)
                        }),
                )
            }
            menu = menu
                .item(
                    MenuItem::new(t!("editor-swap")).on_select(move |s: &mut Deck| {
                        select(s, i);
                        prefs::swap(s, i)
                    }),
                )
                .item(
                    MenuItem::new(t!("commands-move-widget"))
                        .shortcut(commands::hint(s, 14))
                        .on_select_tx(move |s: &mut Deck, tx| commands::move_widget(s, i, tx)),
                )
                .item(
                    MenuItem::new(t!("common-duplicate"))
                        .shortcut(commands::hint(s, 24))
                        .on_select(move |s: &mut Deck| {
                            s.edit.menu = None;
                            duplicate(s, i)
                        }),
                )
                .separator()
                .item(
                    MenuItem::new(t!("common-remove"))
                        .danger(true)
                        .on_select(move |s: &mut Deck| remove(s, i)),
                );
        }
        Target::Library(kind) => {
            menu = menu.item(MenuItem::new(t!("editor-add-to-screen")).on_select(
                move |s: &mut Deck| {
                    s.edit.menu = None;
                    add(s, kind);
                    prefs::close(s)
                },
            ));
            let i = s.edit.selected;
            if let Some(widget) = s.layouts[s.page].get(i)
                && instead(s, i, kind).is_some()
            {
                menu = menu.item(
                    MenuItem::new(t!("editor-replace", widget = name(widget.kind))).on_select(
                        move |s: &mut Deck| {
                            if let Some(list) = instead(s, i, kind) {
                                commit(s, list, i);
                                prefs::close(s)
                            }
                        },
                    ),
                )
            }
        }
    }
    let anchor = menu
        .on_close(|s: &mut Deck| s.edit.menu = None)
        .build(k, layer);
    frame.child(anchor)
}

/// Everything that can be set for the selected widget.
pub fn inspector(s: &Deck, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let p = s.page;
    let i = s.edit.selected;
    let selected = s.layouts[p].get(i);
    let mut editor = col().key("widget-inspector").w(w).gap(10.);
    let Some(r) = selected else { return editor };
    if s.edit.styling {
        return editor.child(style(s, w, k, layer));
    }
    if r.kind == kinds::IMAGE && r.mode == 1 && extras::selected_clip(s).is_some() {
        let mut line = row().gap(8.).child(
            controls::button(if s.edit.reposition {
                t!("common-done")
            } else {
                t!("editor-reposition")
            })
            .on_press(|s: &mut Deck| s.edit.reposition = !s.edit.reposition)
            .build(k)
            .clickable(),
        );
        if s.edit.reposition {
            line = line.child(
                controls::button(t!("editor-center"))
                    .on_press(|s: &mut Deck| {
                        if let Some(v) = extras::selected_clip(s) {
                            v.center()
                        }
                    })
                    .build(k)
                    .clickable(),
            )
        }
        editor = editor.child(line)
    }
    if r.kind == kinds::IMAGE && s.tools.browsing {
        return editor.child(extras::history(s, w, k));
    }
    if kinds::is_clock(r.kind) {
        return editor.child(dashboard::clock_settings(s, w, k, i));
    }
    if (10..=14).contains(&r.kind) {
        return editor.child(dashboard::editor(s, w, k, layer).key("settings"));
    }
    {
        let spacing = controls::choice(
            k,
            "spacing",
            &[
                t!("common-standard"),
                t!("common-tight"),
                t!("editor-roomy"),
            ],
            r.spacing as usize,
            move |s, n| s.layouts[p][i].spacing = n as u8,
        );
        let mut rows = Vec::new();
        if kinds::is_picture(r.kind) {
            rows.push(extras::source(s, r.kind, k))
        }
        if r.kind == kinds::IMAGE
            && let Some(v) = extras::selected_clip(s)
        {
            rows.extend(playback::settings(s, k, v, w));
            rows.push(variant(s, k));
            return editor.child(group(w, rows).key("settings"));
        }
        if kinds::is_chart(r.kind) {
            if let Some(slot) = s.edit.thresholds.slot
                && charts::panel::enabled(*r)
            {
                return editor.child(thresholds::panel(s, w, k, slot).key("settings"));
            }
            if let Some(picker) = charts::panel::settings(s, *r, w, k, layer, &mut rows) {
                rows.push(setting(t!("editor-padding"), "", spacing));
                return editor.child(
                    col()
                        .gap(10.)
                        .child(picker)
                        .child(group(w, rows))
                        .key("settings"),
                );
            }
        }
        if matches!(
            r.kind,
            kinds::AIR
                | kinds::DAYLIGHT
                | kinds::WIND
                | kinds::TEMPERATURE
                | kinds::RAIN
                | kinds::POWER
        ) {
            rows.push(setting(
                t!("weather-city"),
                "",
                lookup::menu(s, k, layer, w, None),
            ))
        }
        if folder::holds(r.kind) {
            return editor.child(folder::settings(s, r.id, w, k, layer));
        } else if r.kind == kinds::DRIVES {
            rows.push(devices::drives(s, *r, k, layer))
        } else if r.kind == timers::KIND {
            return editor.child(timers::settings(s, r.id, w, k));
        } else if r.kind == clipboard::KIND {
            rows.push(clipboard::settings(s, r.id, k))
        } else if r.kind == game::KIND {
            rows.extend(game::settings(s, k))
        } else if matches!(r.kind, links::OBS | links::LIGHTS | voice::KIND) {
            rows.push(connections::line(s, r.kind, k))
        } else if kinds::is_twitch(r.kind) {
            rows.push(connections::line(s, r.kind, k));
            rows.extend(twitch::settings(s, *r, k))
        } else if kinds::is_unifi(r.kind) {
            rows.push(connections::line(s, r.kind, k));
            rows.extend(unifi::settings(s, *r, k, layer))
        } else if r.kind == kinds::RAIN {
            rows.push(rain::source(s))
        } else if r.kind == kinds::POWER {
            rows.extend(power::settings(s, w, k, layer))
        } else if r.kind == kinds::LAG {
            rows.extend(lag::settings(s, k))
        } else if r.kind == kinds::RACE {
            rows.extend(race::settings(s, k))
        } else if r.kind == kinds::OWN {
            rows.extend(own::settings(s, r.id, k))
        } else if r.kind == kinds::AGENTS {
            rows.extend(agents::settings(s, k))
        } else if r.kind == kinds::HOUSE {
            rows.push(connections::line(s, r.kind, k));
            rows.extend(house::settings(s, r.id, k))
        } else if r.kind == kinds::MESSAGES {
            rows.push(messages::settings(s, r.id, k))
        } else if r.kind == kinds::DAY {
            rows.extend(day::settings(s, r.id, w, k, layer))
        } else if work::asks(r.kind) {
            rows.extend(work::settings(s, *r, w, k, layer));
        } else if r.kind == kinds::DICE && r.face == dice::PIPS {
            // Spots go up to six, so there is no kind of die to choose.
        } else if matches!(r.kind, kinds::KEYBOARD | kinds::DICE) {
            let die = r.kind == kinds::DICE;
            let title = if die {
                t!("dice-type")
            } else {
                t!("media-keyboard-layout")
            };
            let current = if die {
                dice::index(r.mode)
            } else {
                r.mode as usize
            };
            let names: &[&str] = if die {
                &[
                    id!("dice-d4"),
                    id!("dice-d6"),
                    id!("dice-d8"),
                    id!("dice-d10"),
                    id!("dice-d12"),
                    id!("dice-d20"),
                ]
            } else {
                &[
                    id!("media-layout-english"),
                    id!("media-layout-numbers"),
                    id!("media-layout-danish"),
                    id!("media-layout-norwegian"),
                    id!("media-layout-swedish"),
                ]
            };
            let options = names
                .iter()
                .map(|t| rune_kit::ComboboxOption::new(*t, language::text(t)))
                .collect::<Vec<_>>();
            let menu = controls::select(
                if die { "die-type" } else { "keyboard-layout" },
                &s.keyboard_menu,
                &options,
                |s: &mut Deck| &mut s.keyboard_menu,
            )
            .label(title)
            .current(Some(names[current]))
            .width(w)
            .search_placeholder(if die {
                t!("dice-search")
            } else {
                t!("media-search-layouts")
            })
            .search_label(title)
            .empty_message(t!("common-no-matches"))
            .on_choose(move |s, id, _| {
                if let Some(index) = names.iter().position(|v| *v == id) {
                    if current == index {
                        return;
                    }
                    if die {
                        s.layouts[p][i].mode = dice::MODES[index];
                        instruments::Sessions::set_number(s, s.layouts[p][i].id, 0)
                    } else {
                        s.layouts[p][i].mode = index as u8;
                    }
                    save(s)
                }
            })
            .build_select(s, k, layer);
            rows.push(setting(title, "", menu));
        } else {
            if r.kind == kinds::WATER {
                rows.extend(drink(s, k, i))
            }
            rows.push(variant(s, k))
        }
        if r.kind == kinds::WATER {
            let r = *r;
            rows.push(setting(
                t!("counters-water-reset"),
                "",
                controls::choice(
                    k,
                    "water-reset",
                    &[t!("counters-water-manually"), t!("counters-water-daily")],
                    usize::from(drinks::is_daily(r.mode)),
                    move |s, n| {
                        s.layouts[p][i].mode =
                            drinks::mode(drinks::goal(r.mode), n == 1, drinks::drink(r.mode));
                        if n == 1 {
                            instruments::start_daily(s, r.id)
                        }
                    },
                ),
            ));
        }
        if matches!(r.kind, kinds::SENSOR_LIST | kinds::RESOURCES | kinds::SCOREBOARD..=kinds::NPM | kinds::NOTE..=kinds::DEADLINE)
        {
            rows.push(updates::setting_row(s, k, layer))
        }
        if r.kind != kinds::STOCK {
            rows.push(setting(t!("editor-padding"), "", spacing));
        }
        let settings = group(w, rows);
        if let Some(names) = faces::names(r.kind) {
            let previews = faces::picker(s, w, i, &names);
            return editor.child(
                col()
                    .gap(10.)
                    .child(previews)
                    .child(settings)
                    .key("settings"),
            );
        }
        editor.child(settings.key("settings"))
    }
}

/// What the water tracker counts, and its colour.
fn drink(s: &Deck, k: &Kit, i: usize) -> [El; 2] {
    let p = s.page;
    let mode = s.layouts[p][i].mode;
    let names = [
        t!("counters-drink-water"),
        t!("counters-drink-soda"),
        t!("counters-drink-wine"),
    ];
    let drink = drinks::drink(mode) as usize;
    [
        setting(
            t!("counters-drink"),
            "",
            controls::choice(k, "drink", &names, drink, move |s, n| {
                s.layouts[p][i].mode =
                    drinks::mode(drinks::goal(mode), drinks::is_daily(mode), n as u8)
            }),
        ),
        studio::color(
            s,
            (p, i),
            k,
            t!("counters-drink-color"),
            Some(drinks::color(s, mode)),
        ),
    ]
}
