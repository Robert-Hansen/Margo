pub use margo_ui_timers::folder::*;

use super::*;

const STEPS: usize = 12;
const LEVELS: [u8; 5] = [10, 25, 50, 75, 100];
const WAITS: [u8; 5] = [1, 3, 5, 10, 30];

pub fn capacity(s: &Deck, id: u64) -> usize {
    s.layouts[s.page]
        .iter()
        .find(|r| holds(r.kind) && r.id == id)
        .map_or(0, |r| {
            if r.kind == MACRO {
                STEPS
            } else {
                r.folder_columns() * 3
            }
        })
}

fn grid_columns(count: usize, cols: usize) -> usize {
    if cols == 3 && count <= 4 {
        2
    } else {
        cols.min(count.max(2))
    }
}

pub fn sample(s: &mut Deck) {
    let id = s.layouts[0][0].id;
    let mut f = Folder::default();
    f.items.extend(
        [
            Action::Play,
            Action::MicMute,
            Action::SoundSettings,
            Action::NextTrack,
        ]
        .map(Item::new),
    );
    s.work.set(id, serde_json::to_string(&f).unwrap(), 0);
}

// Neither export machine paths nor trust an executable supplied by an import.
pub fn portable(raw: &str) -> String {
    let mut f = Folder::parse(raw);
    for item in &mut f.items {
        if matches!(item.action, Action::Application(_)) {
            item.action = Action::Application(None)
        }
        if matches!(item.action, Action::Shortcut(_)) {
            item.action = Action::Shortcut(None)
        }
        if matches!(item.action, Action::DiscordJoin(_)) {
            item.action = Action::DiscordJoin(None)
        }
    }
    serde_json::to_string(&f).unwrap()
}

/// How many buttons have to be set up again after an import.
pub fn unset(raw: &str) -> usize {
    let f = Folder::parse(raw);
    let empty = |i: &&Item| {
        matches!(
            i.action,
            Action::Application(None) | Action::Shortcut(None) | Action::DiscordJoin(None)
        )
    };
    f.items.iter().filter(empty).count()
}

fn caption(name: &str, width: f32, size: f32) -> El {
    let units = name
        .chars()
        .map(|c| match c {
            'i' | 'l' | ' ' | '.' | '/' | 't' => 0.36,
            'm' | 'M' | 'w' | 'W' => 0.95,
            c if c.is_ascii() => 0.63,
            _ => 1.,
        })
        .sum::<f32>()
        .max(1.);
    label(name, size.min(width / units), ink(0.98))
}

fn icon(item: &Item, d: f32) -> El {
    let (_, symbol, hue) = item.action.info();
    if let Action::Application(Some(path)) = &item.action
        && let Some(pixels) = app_icon(path)
    {
        return el().size(d, d).pixels_fit(&pixels, rune::SurfaceFit::Fit);
    }
    let base = el()
        .size(d, d)
        .center()
        .radius(d * 0.255)
        .gradient(oklcha(0.78, 0.135, hue, 1.), oklcha(0.51, 0.19, hue, 1.))
        .border((d * 0.012).max(0.45), ink(1.).alpha(0.28));
    base.child(if symbol.is_empty() {
        label(
            item.name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string(),
            d * 0.54,
            Color::srgb(0xffffff),
        )
    } else {
        icons::symbol(symbol, d * 0.70, Color::srgb(0xffffff))
    })
}

fn glass(s: &Deck, w: f32, h: f32, r: f32) -> El {
    let [top, low] = themes::glass_ends().unwrap_or_else(|| {
        [
            oklcha(0.68, 0.055, appearance::hue(s), 0.40),
            oklcha(0.36, 0.04, appearance::hue(s), 0.56),
        ]
    });
    el().size(w, h)
        .center()
        .radius(r)
        .backdrop_blur((r * 0.32).clamp(1., 16.))
        .gradient(top, low)
        .border((r * 0.025).clamp(0.6, 2.), ink(1.).alpha(0.24))
}

pub fn draw(s: &Deck, id: u64, w: f32, h: f32, preview: bool, columns: usize) -> El {
    let f = Folder::read(s, id);
    let d = w.min(h * 0.82);
    let n = grid_columns(f.items.len(), columns);
    let count = f.items.len().min(columns * 3);
    let rows = count.div_ceil(n).max(1);
    let width = if columns == 3 { d.min(w) } else { w };
    let side = ((width - d * 0.12) / n as f32).min((d * 0.88) / rows as f32);
    let height = (side * rows as f32 + d * 0.12).min(d);
    let mut grid = glass(s, width, height, height.min(d) * 0.23);
    if f.items.is_empty() {
        grid = grid.child(label("+", d * 0.42, ink(0.85)))
    }
    for (i, item) in f.items.iter().take(count).enumerate() {
        let face = if i + 1 == count && count < f.items.len() {
            el().size(side * 0.84, side * 0.84)
                .center()
                .radius(side * 0.2)
                .fill(ink(1.).alpha(0.13))
                .child(label(
                    format!("+{}", f.items.len() - i),
                    side * 0.31,
                    ink(1.),
                ))
        } else {
            icon(item, side * 0.84)
        };
        let dx = (width - d * 0.12) / n as f32;
        grid = grid.child(face.absolute(
            d * 0.06 + dx * ((i % n) as f32 + 0.5) - side * 0.42,
            d * 0.06 + side * ((i / n) as f32 + 0.08),
        ))
    }
    let tile = col()
        .size(w, h)
        .center()
        .gap(d * 0.045)
        .child(grid)
        .child(caption(&f.name, w * 0.94, d * 0.125));
    if preview {
        return tile;
    }
    gesture(
        tile.key(format!("folder-{id}"))
            .role("button")
            .label(f.name)
            .cursor(rune::Cursor::Pointer)
            .feedback(),
        d / 250.,
        move |s| {
            s.folder.open = Some(id);
            s.folder.error = None
        },
    )
}

pub fn capture(s: &mut Deck, ev: &rune::KeyEvent) -> bool {
    let Some((id, index)) = s.folder.record else {
        return false;
    };
    if s.panel != s.page + 2
        || s.layouts[s.page]
            .get(s.edit.selected)
            .is_none_or(|r| !holds(r.kind) || r.id != id)
    {
        s.folder.record = None;
        return false;
    }
    if ev.key == rune::Key::Escape {
        s.folder.record = None;
        return true;
    }
    let Some(chord) = setup::chord(ev).filter(|c| valid_key(*c)) else {
        return true;
    };
    let item = Item {
        name: setup::describe(chord),
        action: Action::Shortcut(Some(chord)),
    };
    s.folder.record = None;
    if let Some(i) = index {
        let mut f = Folder::read(s, id);
        if let Some(slot) = f.items.get_mut(i) {
            *slot = item;
            f.store(s, id)
        }
    } else {
        add(s, id, item)
    }
    true
}

/// Start a macro from its first step, or stop it if it is still at work.
pub fn start(s: &mut Deck, id: u64) {
    if s.access.viewer {
        return;
    }
    let same = s.folder.running.is_some_and(|r| r.0 == id);
    let busy = !s.folder.steps.is_empty();
    s.folder.steps.clear();
    s.folder.resume = None;
    s.folder.running = None;
    s.folder.failed = None;
    if same && busy {
        return;
    }
    let steps = Folder::read(s, id).items;
    if steps.is_empty() {
        s.folder.failed = Some((id, Instant::now(), t!("folder-steps-in-settings")));
        return;
    }
    s.folder.steps = steps.into_iter().map(|i| i.action).collect();
    s.folder.running = Some((id, Instant::now()));
    advance(s)
}

pub fn macro_tile(s: &Deck, id: u64, w: f32, h: f32, preview: bool) -> El {
    let f = if id == 0 {
        example()
    } else {
        Folder::read(s, id)
    };
    let u = (w / 160.).min(h / 190.);
    let running = s.folder.running.is_some_and(|r| r.0 == id);
    let failed = s.folder.failed.filter(|v| v.0 == id);
    let face = 104. * u;
    // The first thing it opens or joins tells buttons apart best.
    let main = f
        .items
        .iter()
        .find(|i| matches!(i.action, Action::Application(_) | Action::DiscordJoin(_)))
        .or(f.items.first());
    let picture = match main {
        Some(item) => icon(item, face),
        None => el()
            .size(face, face)
            .center()
            .radius(face * 0.255)
            .fill(ink(0.34))
            .child(label("+", 62. * u, ink(1.))),
    };
    let count = f.items.len();
    let note = match failed {
        Some((_, _, why)) => why.into(),
        None if running && s.folder.resume.is_some() => t!("folder-tap-to-stop").into(),
        None if running => t!("folder-running").into(),
        None if count == 0 => t!("folder-add-steps").into(),
        None => t!("folder-steps", count = count),
    };
    let tile = glass(s, w, h, w.min(h) * 0.16).child(
        col()
            .center()
            .gap(8. * u)
            .child(picture)
            .child(caption(&f.name, w * 0.9, 25. * u))
            .child(caption(&note, w * 0.92, 17. * u)),
    );
    if preview {
        return tile;
    }
    gesture(
        tile.key(format!("macro-{id}")).label(f.name).feedback(),
        u,
        move |s| start(s, id),
    )
}

pub fn example() -> Folder {
    let step = |name: &str, action| Item {
        name: name.into(),
        action,
    };
    Folder {
        name: "Game night".into(),
        items: vec![
            step("Join Gaming", Action::DiscordJoin(None)),
            step("Volume 50%", Action::Level(50)),
            step("Play / pause", Action::Play),
        ],
    }
}

pub fn macro_scene(s: &mut Deck) {
    layout::macro_layout(s);
    for (i, r) in s.layouts[0].clone().into_iter().enumerate() {
        if i != 1 {
            s.work
                .set(r.id, serde_json::to_string(&example()).unwrap(), 0)
        }
    }
}

/// A made up macro, for films.
#[cfg(debug_assertions)]
pub fn show(s: &mut Deck, id: u64) {
    s.work
        .set(id, serde_json::to_string(&example()).unwrap(), 0)
}

pub fn macro_settings_scene(s: &mut Deck) {
    macro_scene(s);
    s.panel = 2;
    layout::select(s, 0);
    s.folder.selected = 1;
    s.folder.channels = vec![("1".into(), "Gaming".into())]
}

pub fn layer(s: &Deck, base: El, w: f32, h: f32) -> El {
    let root = el().size(w, h).center().child(base.absolute(0., 0.));
    let Some(id) = s.folder.open else { return root };
    let f = Folder::read(s, id);
    // A folder can navigate the screens underneath it until the user dismisses it.
    let Some(widget) = s
        .layouts
        .iter()
        .flatten()
        .find(|r| r.kind == kinds::FOLDER && r.id == id)
    else {
        return root;
    };
    let [x, y, fw, fh] = widget.pixels(w, h);
    let cols = grid_columns(f.items.len(), widget.folder_columns()).max(f.items.len().div_ceil(3));
    let rows = f.items.len().div_ceil(cols).max(1);
    let u = (w / (cols as f32 * 214. + 140.).max(740.)).min(h / 720.);
    let pitch = if rows <= 2 { 214. } else { 170. } * u;
    let width = pitch * cols as f32 + 72. * u;
    let height = pitch * rows as f32 + 46. * u;
    let mut panel = glass(s, width, height, 52. * u)
        .key("folder-panel")
        .on_press(|_: &mut Deck| {});
    if f.items.is_empty() {
        panel = panel.child(label(t!("folder-empty"), 23. * u, ink(0.95)))
    }
    for (i, item) in f.items.iter().enumerate() {
        let action = item.action.clone();
        let tile = col()
            .size(pitch, pitch)
            .center()
            .gap(pitch * 0.06)
            .absolute(
                36. * u + pitch * (i % cols) as f32,
                23. * u + pitch * (i / cols) as f32,
            )
            .key(format!("shortcut-{i}"))
            .role("button")
            .label(item.name.clone())
            .radius(27. * u)
            .cursor(rune::Cursor::Pointer)
            .hover(ink(1.).alpha(0.09))
            .press(ink(1.).alpha(0.18))
            .feedback()
            .child(icon(item, pitch * 0.57))
            .child(caption(&item.name, pitch * 0.93, pitch * 0.117))
            .on_press(move |s: &mut Deck, tx: &mut Tx| {
                run(s, &action);
                tx.motion(rune::Spring::new(0.27, 0.));
                tx.animated()
            });
        panel = panel.child(tile)
    }
    let shade = el()
        .size(w, h)
        .absolute(0., 0.)
        .key("folder-dismiss")
        .backdrop_blur(10. * u)
        .fill(ink(0.08).alpha(0.69))
        .transition(rune::Transition::opacity())
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            s.folder.close();
            tx.motion(rune::Spring::new(0.27, 0.));
            tx.animated()
        });
    let popup = col()
        .key("folder-popup")
        .center()
        .gap(20. * u)
        .transition(
            rune::Transition::offset(x + fw * 0.5 - w * 0.5, y + fh * 0.5 - h * 0.5)
                .combined(rune::Transition::scale(
                    (fw / width).min(fh / height).clamp(0.24, 0.64),
                ))
                .allow_small_scale(),
        )
        .child(caption(&f.name, width, 37. * u))
        .child(panel)
        .child(label(
            s.folder.error.unwrap_or(t!("folder-tap-outside")),
            21. * u,
            ink(0.83),
        ));
    root.child(shade).child(popup)
}

pub fn rename(s: &mut Deck, id: u64) {
    let mut f = Folder::read(s, id);
    let name = s.work_input.text.trim();
    if name.is_empty() || name.chars().count() > 20 {
        s.status = notices::check(t!("folder-name-length"));
        return;
    }
    f.name = name.to_owned();
    f.store(s, id)
}

pub fn add(s: &mut Deck, id: u64, item: Item) {
    let mut f = Folder::read(s, id);
    if f.items.len() >= capacity(s, id) {
        return;
    }
    s.folder.selected = f.items.len();
    f.items.push(item);
    f.store(s, id)
}

fn browse(s: &mut Deck, id: u64, replace: Option<usize>, tx: &mut Tx) {
    let profile = s.profile;
    let mut options = rune::FileDialogOptions {
        title: t!("folder-choose-file").into(),
        ..Default::default()
    };
    if cfg!(windows) {
        options.filters = vec![(
            t!("folder-apps-and-shortcuts").into(),
            vec!["exe".into(), "lnk".into()],
        )]
    }
    tx.open_file(options, move |s: &mut Deck, result, _| {
        if s.profile != profile
            || !s
                .layouts
                .iter()
                .flatten()
                .any(|r| holds(r.kind) && r.id == id)
        {
            return;
        }
        let path = match result {
            Ok(Some(p)) => p,
            Ok(None) => return,
            Err(_) => {
                s.status = t!("folder-no-picker").into();
                return;
            }
        };
        if !path.is_absolute()
            || (cfg!(windows)
                && !path.extension().is_some_and(|x| {
                    x.eq_ignore_ascii_case("exe") || x.eq_ignore_ascii_case("lnk")
                }))
        {
            s.status = notices::tip(t!("folder-choose-app"));
            return;
        }
        let name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let item = Item {
            name,
            action: Action::Application(Some(path)),
        };
        if let Some(i) = replace {
            let mut f = Folder::read(s, id);
            if let Some(slot) = f.items.get_mut(i) {
                *slot = item;
                f.store(s, id)
            }
        } else {
            add(s, id, item)
        }
    })
}

pub fn settings(s: &Deck, id: u64, w: f32, k: &Kit, layer: &mut Vec<El>) -> El {
    let f = Folder::read(s, id);
    let steps = is_macro(s, id);
    let title = if steps {
        t!("folder-button-name")
    } else {
        t!("folder-folder-name")
    };
    let i = s.folder.selected.min(f.items.len().saturating_sub(1));
    let input = controls::field(title, &s.work_input)
        .on_edit(|s: &mut Deck| &mut s.work_input)
        .on_submit(move |s: &mut Deck, _| rename(s, id))
        .build(k);
    let mut rows = vec![setting(
        title,
        "",
        row()
            .center_y()
            .gap(8.)
            .child(el().w(controls::FIELD).child(input))
            .child(
                controls::button(t!("common-apply"))
                    .on_press(move |s: &mut Deck| rename(s, id))
                    .build(k)
                    .clickable(),
            ),
    )];
    let limit = capacity(s, id);
    let compact = f.items.len() > 10;
    let size = if compact { 41. } else { 49. };
    let strip_row = || row().w_full().py(8.).center_y().gap(8.).flex_wrap();
    let mut strip = strip_row();
    let mut icons = col().py(5.);
    for (j, item) in f.items.iter().enumerate() {
        if j == 12 {
            icons = icons.child(strip);
            strip = strip_row()
        }
        strip = strip.child(
            el().size(size, size)
                .center()
                .radius(13.)
                .key(format!("folder-item-{j}"))
                .role("button")
                .label(item.name.clone())
                .focusable(true)
                .cursor(rune::Cursor::Pointer)
                .border(2., if i == j { controls::mark() } else { ui(0.35) })
                .hover(ui(0.36))
                .press(ui(0.44))
                .feedback()
                .child(icon(item, size - 13.))
                .on_press(move |s: &mut Deck| s.folder.selected = j),
        )
    }
    if !f.items.is_empty() {
        rows.push(icons.child(strip))
    }
    if s.folder.record.is_some_and(|(key, _)| key == id) {
        rows.push(setting(
            &t!("folder-record-help", key = setup::MOD, alt = setup::ALT),
            t!("folder-record-hint"),
            controls::button(t!("common-cancel"))
                .on_press(|s: &mut Deck| s.folder.record = None)
                .build(k)
                .clickable(),
        ));
        return group(w, rows).key("settings");
    }
    if let Some(item) = f.items.get(i) {
        let mut controls = row().center_y().gap(6.);
        if matches!(item.action, Action::Shortcut(_)) {
            controls = controls.child(
                controls::button(t!("folder-record"))
                    .on_press(move |s: &mut Deck| s.folder.record = Some((id, Some(i))))
                    .build(k)
                    .clickable(),
            )
        }
        if matches!(item.action, Action::Application(_)) {
            controls = controls.child(
                controls::button(t!("profiles-choose-app"))
                    .on_press(move |s: &mut Deck, tx: &mut Tx| browse(s, id, Some(i), tx))
                    .build(k)
                    .clickable(),
            )
        }
        let numbers = match item.action {
            Action::Level(now) => Some((&LEVELS, now, "%", Action::Level as fn(u8) -> Action)),
            Action::Wait(now) => Some((&WAITS, now, " s", Action::Wait as fn(u8) -> Action)),
            _ => None,
        };
        if let Some((all, now, unit, make)) = numbers {
            let names = all.map(|n| format!("{n}{unit}"));
            controls = controls.child(controls::choice_action(
                k,
                "folder-number",
                &names.each_ref().map(String::as_str),
                all.iter().position(|n| *n == now).unwrap_or(0),
                move |s, n| {
                    let mut f = Folder::read(s, id);
                    if let Some(item) = f.items.get_mut(i) {
                        *item = Item::new(make(all[n]));
                        f.store(s, id)
                    }
                },
            ))
        }
        for (dir, key) in [(-1isize, "left"), (1, "right")] {
            let j = i.saturating_add_signed(dir);
            let enabled = i != j && j < f.items.len();
            let b = el()
                .size(30., 28.)
                .center()
                .role("button")
                .label(t!("folder-move", key = key))
                .key(format!("move-{key}"))
                .radius(7.)
                .fill(ui(0.34))
                .child(icons::symbol(
                    key,
                    16.,
                    if enabled { ui(0.96) } else { ui(0.52) },
                ));
            controls = controls.child(if enabled {
                b.focusable(true)
                    .cursor(rune::Cursor::Pointer)
                    .hover(ui(0.44))
                    .press(ui(0.5))
                    .feedback()
                    .on_press(move |s: &mut Deck| {
                        let mut f = Folder::read(s, id);
                        if i < f.items.len() && j < f.items.len() {
                            f.items.swap(i, j);
                            s.folder.selected = j;
                            f.store(s, id)
                        }
                    })
            } else {
                controls::interactive(b, true).help(if dir < 0 {
                    t!("folder-is-first")
                } else {
                    t!("folder-is-last")
                })
            })
        }
        controls = controls.child(
            controls::button(t!("common-remove"))
                .on_press(move |s: &mut Deck| {
                    let mut f = Folder::read(s, id);
                    if i < f.items.len() {
                        f.items.remove(i);
                        s.folder.selected = i.min(f.items.len().saturating_sub(1));
                        f.store(s, id)
                    }
                })
                .build(k)
                .key("folder-remove")
                .cursor(rune::Cursor::Pointer),
        );
        rows.push(setting(
            &item.name,
            if item.action == Action::Shortcut(None) {
                t!("folder-needs-shortcut")
            } else if item.action == Action::Application(None) {
                t!("folder-needs-app")
            } else if item.action == Action::DiscordJoin(None) {
                t!("folder-needs-channel")
            } else {
                ""
            },
            controls,
        ))
    }
    if f.items.len() < limit {
        let mut actions = vec![
            Action::YouTubeMusic,
            Action::Files,
            Action::Calculator,
            Action::Notes,
            Action::NextScreen,
            Action::PreviousScreen,
            Action::HomeScreen,
            Action::SoundSettings,
        ];
        actions.extend([
            Action::Play,
            Action::NextTrack,
            Action::PreviousTrack,
            Action::Stop,
            Action::Mute,
            Action::VolumeUp,
            Action::VolumeDown,
            Action::MicMute,
        ]);
        // macOS has no way to switch devices without a tool of its own.
        if !cfg!(target_os = "macos") {
            actions.extend([Action::CycleMic, Action::CycleOutput])
        }
        actions.push(Action::Level(50));
        actions.extend([
            Action::DiscordMute,
            Action::DiscordDeafen,
            Action::DiscordLeave,
            Action::ObsRecord,
            Action::ObsStream,
            Action::ObsMic,
            Action::LightsOn,
            Action::LightsOff,
        ]);
        if steps {
            actions.push(Action::Wait(3))
        }
        let mut choices: Vec<(String, Item)> = actions
            .into_iter()
            .map(|a| (a.info().0.into(), Item::new(a)))
            .collect();
        // Favorite channels, marked with a heart on the Discord widget.
        choices.extend(s.folder.channels.iter().map(|(id, name)| {
            let item = Item {
                name: name.clone(),
                action: Action::DiscordJoin(Some(id.clone())),
            };
            (format!("join-{id}"), item)
        }));
        let scenes = s.links.lock().unwrap().scenes();
        choices.extend(scenes.into_iter().map(|name| {
            let item = Item {
                name: name.clone(),
                action: Action::ObsScene(name.clone()),
            };
            (format!("scene-{name}"), item)
        }));
        let options = choices
            .iter()
            .map(|(key, item)| {
                let title = match &item.action {
                    Action::DiscordJoin(_) => t!("calls-join", channel = item.name),
                    Action::ObsScene(name) => t!("folder-obs", name = name),
                    a => a.info().0.into(),
                };
                rune_kit::ComboboxOption::new(key.as_str(), title)
            })
            .collect::<Vec<_>>();
        let menu = controls::select(
            "folder-action",
            &s.keyboard_menu,
            &options,
            |s: &mut Deck| &mut s.keyboard_menu,
        )
        .label(if steps {
            t!("folder-add-step")
        } else {
            t!("folder-add-action")
        })
        .placeholder(if steps {
            t!("folder-add-step")
        } else {
            t!("folder-add-action")
        })
        .width(controls::SIDE)
        .search_placeholder(t!("folder-find-action"))
        .search_label(t!("commands-actions"))
        .on_choose(move |s, key, _| {
            if let Some((_, item)) = choices.iter().find(|c| c.0 == key) {
                add(s, id, item.clone())
            }
        })
        .build_select(s, k, layer);
        rows.push(setting(
            &if steps {
                t!("folder-steps-of", count = f.items.len(), limit = limit)
            } else {
                t!("folder-items-of", count = f.items.len(), limit = limit)
            },
            "",
            row()
                .center_y()
                .gap(8.)
                .child(
                    controls::button(t!("folder-add-app"))
                        .on_press(move |s: &mut Deck, tx: &mut Tx| browse(s, id, None, tx))
                        .build(k)
                        .clickable(),
                )
                .child(
                    controls::button(t!("folder-add-shortcut"))
                        .on_press(move |s: &mut Deck| s.folder.record = Some((id, None)))
                        .build(k)
                        .key("add-shortcut")
                        .cursor(rune::Cursor::Pointer),
                )
                .child(menu),
        ))
    } else {
        let count = f.items.len();
        let message = if steps {
            t!("folder-steps-full", count = count)
        } else if count == LIMIT {
            t!("folder-items-full").into()
        } else if count > limit {
            t!(
                "folder-items-all",
                count = count,
                units = 3 * (count / 3) + 1
            )
        } else {
            t!("folder-items-widen", count = count, units = limit + 1)
        };
        rows.push(muted(message).my(10.))
    }
    group(w, rows).key("settings")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_macros_leave_out_private_parts() {
        let mut f = example();
        f.items[0].action = Action::DiscordJoin(Some("123456".into()));
        let raw = portable(&serde_json::to_string(&f).unwrap());
        assert!(!raw.contains("123456") && raw.contains("Level"));
    }
}
