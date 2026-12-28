//! The settings of a line: when, only if, and what then.
use super::words::{buttons, called, clock, house, level, sensor};
use super::*;
use controls::SelectField;
use rune_kit::ComboboxOption;

const GAP: f32 = 8.;
/// How far the buttons beside a percentage go.
const STEP: f32 = 5.;
/// The longest time before a meeting, in minutes.
const EARLY: f32 = 60.;
/// The time between two choices, in minutes.
const QUARTER: usize = 15;

/// One of the things to wait for.
struct Kind {
    glyph: &'static str,
    name: &'static str,
    is: fn(&When) -> bool,
    make: fn(&Deck) -> When,
}

fn kinds() -> [Kind; 8] {
    let kind = |glyph, name, is, make| Kind {
        glyph,
        name,
        is,
        make,
    };
    [
        kind(
            "time",
            t!("scenes-kind-time"),
            |w| matches!(w, When::Time(..)),
            |_| When::Time(8 * 60, 16 * 60),
        ),
        kind(
            "sun",
            t!("scenes-kind-sun"),
            |w| matches!(w, When::Night | When::Day),
            |_| When::Night,
        ),
        kind(
            "home",
            t!("scenes-kind-people"),
            |w| matches!(w, When::Home | When::Away),
            |_| When::Home,
        ),
        kind(
            "play",
            t!("scenes-kind-game"),
            |w| *w == When::Game,
            |_| When::Game,
        ),
        kind(
            "maximize",
            t!("scenes-kind-app"),
            |w| matches!(w, When::App(_)),
            |_| When::App(String::new()),
        ),
        kind(
            "headphones",
            t!("scenes-kind-call"),
            |w| *w == When::Call,
            |_| When::Call,
        ),
        kind(
            "temp",
            t!("scenes-kind-sensor"),
            |w| matches!(w, When::Sensor { .. }),
            hottest,
        ),
        kind(
            "calendar",
            t!("scenes-kind-meeting"),
            |w| matches!(w, When::Meeting(_)),
            |_| When::Meeting(5),
        ),
    ]
}

/// A good start for a sensor: the first temperature, or what there is.
fn hottest(s: &Deck) -> When {
    let all = devices::catalogue(s);
    let warm = all.iter().find(|v| v.unit.contains('°'));
    let one = warm.or_else(|| all.first());
    When::Sensor {
        key: one.map_or_default(|v| v.key.clone()),
        above: true,
        level: one.map_or(85., usual),
    }
}

/// Where most people want to hear about a sensor.
fn usual(v: &devices::Sensor) -> f32 {
    if v.unit.contains('°') {
        85.
    } else {
        (v.max * 0.9 / step(v)).round() * step(v)
    }
}

/// How far a sensor goes with one touch: five degrees, or a round part of its range.
fn step(v: &devices::Sensor) -> f32 {
    let part = (v.max / 20.).max(1.);
    let ten = 10f32.powf(part.log10().floor());
    [5., 2., 1.]
        .map(|n| n * ten)
        .into_iter()
        .find(|n| *n <= part)
        .unwrap_or(1.)
}

fn tile(i: usize, kind: &Kind, w: f32, on: bool) -> El {
    let make = kind.make;
    let is = kind.is;
    controls::navigation(
        row()
            .w(w)
            .min_h(48.)
            .px(12.)
            .py(8.)
            .gap(10.)
            .center_y()
            .fill(ui(0.34))
            .border(1.5, if on { brand() } else { ui(0.4) })
            .child(icons::symbol(kind.glyph, 18., ui(0.95)))
            .child(body(kind.name).min_w(0.).shrink().wrap()),
        on,
    )
    .role("radio")
    .label(kind.name.to_owned())
    .key(format!("scene-when-{}", kind.glyph))
    .on_press(move |s: &mut Deck| {
        if !is(&s.scenes.scenes[i].when) {
            let when = make(s);
            change(s, i, |v| {
                v.when = when.clone();
                // It would never begin.
                v.calm &= v.when != When::Game;
                v.home &= !matches!(v.when, When::Home | When::Away)
            })
        }
    })
}

/// A list to choose from. The first entry stands for nothing.
fn pick(
    s: &Deck,
    k: &Kit,
    layer: &mut Vec<El>,
    menu: Menu,
    name: &str,
    options: &[ComboboxOption],
    now: String,
    set: impl Fn(&mut Deck, &str) + 'static,
) -> El {
    controls::select(
        format!("scene-{menu:?}").to_lowercase(),
        &s.scenes.menus[menu as usize],
        options,
        move |s: &mut Deck| &mut s.scenes.menus[menu as usize],
    )
    .label(name)
    .current(Some(&now))
    .width(260.)
    .menu_width(320.)
    .on_choose(move |s, id, _| set(s, id))
    .build_select(s, k, layer)
}

fn option(id: impl ToString, name: impl Into<String>) -> ComboboxOption {
    ComboboxOption::new(id.to_string(), name.into())
}

/// A value between two buttons that change it.
fn stepper(key: &str, value: &str, set: impl Fn(&mut Deck, f32) + Clone + 'static) -> El {
    let one = |glyph: &str, name: &str, way: f32| {
        let set = set.clone();
        controls::icon_button(name, glyph, ui(0.95))
            .size(36., 34.)
            .fill(ui(0.36))
            .on_press(move |s: &mut Deck| set(s, way))
            .key(format!("{key}-{glyph}"))
    };
    row()
        .gap(6.)
        .center_y()
        .child(one("minus", t!("scenes-less"), -1.))
        .child(row().min_w(64.).center().child(body(value)))
        .child(one("plus", t!("scenes-more"), 1.))
}

fn moved(now: f32, way: f32, step: f32, [low, high]: [f32; 2]) -> f32 {
    let steps = now / step + way * 0.999;
    let steps = if way > 0. {
        steps.floor()
    } else {
        steps.ceil()
    };
    (steps * step).clamp(low, high)
}

fn detail(s: &Deck, i: usize, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let v = &s.scenes.scenes[i];
    let two = |key, names: [&str; 2], second: bool, set: fn(bool) -> When| {
        controls::choice_action(k, key, &names, usize::from(second), move |s, n| {
            change(s, i, |v| v.when = set(n == 1))
        })
    };
    match &v.when {
        When::Game => vec![muted(t!("scenes-game-help")).w_full().wrap().py(12.)],
        When::Call => vec![muted(t!("scenes-call-help")).w_full().wrap().py(12.)],
        When::Time(from, to) => {
            let mut one = |menu, name: &str, now: u16| {
                let mut all: Vec<u16> = (0..DAY).step_by(QUARTER).collect();
                if !all.contains(&now) {
                    all.push(now);
                    all.sort_unstable()
                }
                let options: Vec<_> = all.iter().map(|m| option(m, clock(*m))).collect();
                let set = move |s: &mut Deck, id: &str| {
                    let Ok(minute) = id.parse::<u16>() else {
                        return;
                    };
                    change(s, i, |v| {
                        if let When::Time(from, to) = &mut v.when {
                            *if menu == Menu::From { from } else { to } = minute
                        }
                    })
                };
                let list = pick(s, k, layer, menu, name, &options, now.to_string(), set);
                setting(name, "", list)
            };
            vec![
                one(Menu::From, t!("scenes-from"), *from),
                one(Menu::To, t!("scenes-until"), *to),
            ]
        }
        When::Night | When::Day => {
            let names = [t!("scenes-when-night"), t!("scenes-when-day")];
            let set = |day| if day { When::Day } else { When::Night };
            let choice = two("scene-sun", names, v.when == When::Day, set);
            vec![setting(
                t!("scenes-kind-sun"),
                t!("scenes-sun-help"),
                choice,
            )]
        }
        When::Home | When::Away => {
            let names = [t!("scenes-comes"), t!("scenes-goes")];
            let set = |away| if away { When::Away } else { When::Home };
            let choice = two("scene-people", names, v.when == When::Away, set);
            vec![setting(
                t!("scenes-kind-people"),
                t!("scenes-people-help"),
                choice,
            )]
        }
        When::App(name) => {
            let mut all = s.profiles.apps.names.clone();
            if !name.is_empty() {
                all.push(name.clone())
            }
            all.sort_by_key(|name| name.to_lowercase());
            all.dedup_by_key(|name| name.to_lowercase());
            let options: Vec<_> = all.iter().map(|v| option(v, profiles::app(v))).collect();
            let set = move |s: &mut Deck, id: &str| {
                let name = id.to_owned();
                change(s, i, |v| v.when = When::App(name.clone()))
            };
            let title = t!("scenes-kind-app");
            let list = pick(s, k, layer, Menu::App, title, &options, name.clone(), set);
            vec![setting(title, t!("scenes-app-help"), list)]
        }
        When::Sensor {
            key,
            above,
            level: at,
        } => watched(s, i, k, layer, (key, *above, *at)),
        When::Meeting(early) => {
            let step = move |s: &mut Deck, way: f32| {
                change(s, i, |v| {
                    if let When::Meeting(early) = &mut v.when {
                        *early = moved(f32::from(*early), way, 1., [0., EARLY]) as u16
                    }
                })
            };
            let value = t!("common-minutes-short", count = *early);
            vec![setting(
                t!("scenes-early"),
                t!("scenes-early-help"),
                stepper("scene-early", &value, step),
            )]
        }
    }
}

/// Which sensor, and where it begins to matter.
fn watched(
    s: &Deck,
    i: usize,
    k: &Kit,
    layer: &mut Vec<El>,
    (key, above, at): (&str, bool, f32),
) -> Vec<El> {
    let all = devices::catalogue(s);
    // The long name only where two sensors share the short one: it does not fit the field.
    let named = |v: &devices::Sensor| {
        let short = called(v);
        let same = all.iter().filter(|o| called(o) == short).count();
        option(&v.key, if same > 1 { &v.name } else { short })
    };
    let options: Vec<_> = all.iter().map(named).collect();
    let title = t!("scenes-kind-sensor");
    let set = move |s: &mut Deck, id: &str| {
        let mut all = devices::catalogue(s).into_iter();
        if let Some(sensor) = all.find(|v| v.key == id) {
            change(s, i, |v| {
                v.when = When::Sensor {
                    key: sensor.key.clone(),
                    above: true,
                    level: usual(&sensor),
                }
            })
        }
    };
    let list = pick(s, k, layer, Menu::Sensor, title, &options, key.into(), set);
    let one = all.iter().find(|v| v.key == key);
    let (size, high) = one.map_or((STEP, 1000.), |v| (step(v), v.max.max(at)));
    let step = move |s: &mut Deck, way: f32| {
        change(s, i, |v| {
            if let When::Sensor { level, .. } = &mut v.when {
                *level = moved(*level, way, size, [0., high])
            }
        })
    };
    let side = controls::choice_action(
        k,
        "scene-side",
        &[t!("scenes-above"), t!("scenes-below")],
        usize::from(!above),
        move |s, n| {
            change(s, i, |v| {
                if let When::Sensor { above, .. } = &mut v.when {
                    *above = n == 0
                }
            })
        },
    );
    let unit = sensor(s, key).map_or("", |v| v.1);
    let mark = stepper("scene-level", &level(at, unit), step);
    vec![
        setting(title, "", list),
        setting(t!("scenes-side"), t!("scenes-side-help"), side),
        setting(t!("scenes-level"), "", mark),
    ]
}

/// A switch that belongs to a line.
fn switch(
    k: &Kit,
    i: usize,
    key: &str,
    [name, help]: [&str; 2],
    on: bool,
    set: fn(&mut Scene),
) -> El {
    let toggle = controls::toggle(name, on)
        .on_toggle(move |s: &mut Deck| change(s, i, set))
        .build(k)
        .key(key.to_owned());
    setting(name, help, toggle)
}

/// A switch, and beside it how much while it is on.
fn amount(
    k: &Kit,
    [key, name, help]: [&str; 3],
    now: Option<String>,
    step: impl Fn(&mut Deck, f32) + Clone + 'static,
    flip: impl Fn(&mut Deck) + 'static,
) -> El {
    let toggle = controls::toggle(name, now.is_some())
        .on_toggle(flip)
        .build(k)
        .key(key.to_owned());
    let mut both = row().gap(14.).center_y();
    if let Some(value) = now {
        both = both.child(stepper(&format!("{key}-level"), &value, step))
    }
    setting(name, help, both.child(toggle))
}

fn then(s: &Deck, i: usize, k: &Kit, layer: &mut Vec<El>) -> Vec<El> {
    let v = &s.scenes.scenes[i];
    let keep = || option("", t!("scenes-keep"));
    let mut rows = Vec::new();

    let screens = (0..s.layouts.len()).map(|p| option(p, display_name(s, p)));
    let screens: Vec<_> = std::iter::once(keep()).chain(screens).collect();
    let now = v.screen.map_or_default(|p| p.to_string());
    let name = t!("scenes-open-screen");
    let list = pick(
        s,
        k,
        layer,
        Menu::Screen,
        name,
        &screens,
        now,
        move |s, id| {
            let page = id.parse().ok();
            let profile = s.profile;
            change(s, i, |v| {
                v.screen = page;
                v.profile = page.map(|_| profile)
            })
        },
    );
    rows.push(setting(name, "", list));

    let percent = |level: u8| format!("{level} %");
    rows.push(amount(
        k,
        [
            "scene-lights",
            t!("widgets-lights"),
            t!("scenes-lights-help"),
        ],
        v.lights.as_ref().map(|l| match l.level {
            0 => t!("common-off").into(),
            level => percent(level),
        }),
        move |s, way| {
            change(s, i, |v| {
                if let Some(l) = &mut v.lights {
                    l.level = moved(f32::from(l.level), way, STEP, [0., 100.]) as u8
                }
            })
        },
        move |s| {
            change(s, i, |v| {
                let on = Lights {
                    level: 50,
                    lamp: None,
                };
                v.lights = v.lights.is_none().then_some(on)
            })
        },
    ));
    let lamps: Vec<_> = {
        let hub = s.links.lock().unwrap();
        let all = hub.lamps.rows.iter();
        all.map(|l| (l.id.clone(), l.name.clone())).collect()
    };
    if let Some(lights) = v.lights.as_ref().filter(|_| !lamps.is_empty()) {
        let all = option("", t!("scenes-all-lights"));
        let rest = lamps.into_iter().map(|(id, name)| option(id, name));
        let options: Vec<_> = std::iter::once(all).chain(rest).collect();
        let now = lights.lamp.clone().unwrap_or_default();
        let name = t!("scenes-which-light");
        let list = pick(
            s,
            k,
            layer,
            Menu::Lamp,
            name,
            &options,
            now,
            move |s, id| {
                let lamp = (!id.is_empty()).then(|| id.to_owned());
                change(s, i, |v| {
                    if let Some(l) = &mut v.lights {
                        l.lamp.clone_from(&lamp)
                    }
                })
            },
        );
        rows.push(setting(name, "", list))
    }

    rows.push(amount(
        k,
        ["scene-volume", t!("common-volume"), ""],
        v.volume.map(percent),
        move |s, way| {
            change(s, i, |v| {
                if let Some(level) = &mut v.volume {
                    *level = moved(f32::from(*level), way, STEP, [0., 100.]) as u8
                }
            })
        },
        move |s| change(s, i, |v| v.volume = v.volume.is_none().then_some(30)),
    ));
    let tell = [t!("scenes-tell"), t!("scenes-tell-help")];
    rows.push(switch(k, i, "scene-tell", tell, v.tell, |v| {
        v.tell = !v.tell
    }));

    let themes = themes::all().iter().map(|t| option(t.slug(), t.name()));
    let themes: Vec<_> = std::iter::once(keep()).chain(themes).collect();
    let now = v.theme.clone().unwrap_or_default();
    let name = t!("common-theme");
    let list = pick(
        s,
        k,
        layer,
        Menu::Theme,
        name,
        &themes,
        now,
        move |s, id| {
            let theme = (!id.is_empty()).then(|| id.to_owned());
            change(s, i, |v| v.theme.clone_from(&theme))
        },
    );
    rows.push(setting(name, t!("scenes-theme-help"), list));
    let dim = [t!("scenes-dim-display"), t!("scenes-touch-display-help")];
    rows.push(switch(k, i, "scene-dim", dim, v.dim, |v| v.dim = !v.dim));

    let all = buttons(s);
    if !all.is_empty() {
        let all = all.into_iter().map(|(id, name)| option(id, name));
        let options: Vec<_> = std::iter::once(option("", t!("common-none")))
            .chain(all)
            .collect();
        let now = v.button.map_or_default(|id| id.to_string());
        let name = t!("widgets-macro");
        let list = pick(
            s,
            k,
            layer,
            Menu::Button,
            name,
            &options,
            now,
            move |s, id| {
                let button = id.parse().ok();
                change(s, i, |v| v.button = button)
            },
        );
        rows.push(setting(name, t!("scenes-button-help"), list))
    }
    let all = house(s);
    if !all.is_empty() || v.house.is_some() {
        let all = all.into_iter().map(|(id, name)| option(id, name));
        let options: Vec<_> = std::iter::once(option("", t!("common-none")))
            .chain(all)
            .collect();
        let now = v.house.clone().unwrap_or_default();
        let name = t!("scenes-house");
        let list = pick(
            s,
            k,
            layer,
            Menu::House,
            name,
            &options,
            now,
            move |s, id| {
                let scene = (!id.is_empty()).then(|| id.to_owned());
                change(s, i, |v| v.house.clone_from(&scene))
            },
        );
        rows.push(setting(name, t!("scenes-house-help"), list))
    }
    let back = [t!("scenes-back"), t!("scenes-back-help")];
    rows.push(switch(k, i, "scene-back", back, v.back, |v| {
        v.back = !v.back
    }));
    rows
}

/// What line `i` waits for, and what it changes.
pub fn settings(s: &Deck, i: usize, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let v = &s.scenes.scenes[i];
    let columns = if w > 640. { 4. } else { 2. };
    let one = ((w - GAP * (columns - 1.)) / columns).floor();
    let tiles = kinds();
    let tiles = tiles
        .iter()
        .map(|kind| tile(i, kind, one, (kind.is)(&v.when)));
    let tiles = row().w_full().flex_wrap().gap(GAP).children(tiles);
    let title = |name: &str| controls::section(name).pt(14.);
    let when = col()
        .w_full()
        .gap(GAP)
        // The tiles are found by the same words, so this is no heading of its own.
        .child(label(t!("common-when"), 15., ui(0.94)).pt(18.))
        .child(tiles);
    let mut all = col()
        .w_full()
        .child(findable(when, t!("common-when"), t!("scenes-when-words")));
    if let Some(note) = missing(s, v) {
        all = all.child(
            row()
                .w_full()
                .pt(12.)
                .gap(9.)
                .center_y()
                .child(icons::symbol("caution", 16., ui(0.9)))
                .child(body(note).min_w(0.).shrink().wrap()),
        )
    }
    let mut only = Vec::new();
    if !matches!(v.when, When::Home | When::Away) {
        let name = [t!("scenes-only-home"), ""];
        only.push(switch(k, i, "scene-home", name, v.home, |v| {
            v.home = !v.home
        }))
    }
    let name = [t!("scenes-only-weekdays"), ""];
    let weekdays = |v: &mut Scene| v.weekdays = !v.weekdays;
    only.push(switch(k, i, "scene-weekdays", name, v.weekdays, weekdays));
    if v.when != When::Game {
        let name = [t!("scenes-only-calm"), ""];
        only.push(switch(k, i, "scene-calm", name, v.calm, |v| {
            v.calm = !v.calm
        }))
    }
    let remove = controls::hold(k, t!("profiles-remove-rule"), "scene-remove", move |s| {
        remove(s, i)
    });
    all.child(group(w, detail(s, i, k, layer)))
        .child(title(t!("scenes-only")))
        .child(group(w, only))
        .child(title(t!("scenes-then")))
        .child(group(w, then(s, i, k, layer)))
        .child(findable(
            row().w_full().justify_end().py(10.).child(remove),
            t!("profiles-remove-rule"),
            "",
        ))
}
