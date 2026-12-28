pub use margo_ui_gauges::extras::*;

use super::*;
use rune::{ImageCache, SurfaceFit};
use std::path::PathBuf;

pub fn remember(list: &mut Vec<PathBuf>, path: PathBuf) {
    list.retain(|p| p != &path);
    list.insert(0, path);
}

fn persist(s: &mut Deck, sources: Sources, recent: Vec<PathBuf>) -> bool {
    if !cfg!(any(test, feature = "testing"))
        && serde_json::to_vec(&(&sources, &recent))
            .ok()
            .and_then(|b| profiles::write(s.profile, "gallery.json", &b).ok())
            .is_none()
    {
        s.status = t!("media-not-saved").into();
        return false;
    }
    s.status.clear();
    s.tools.recent = recent;
    s.tools.start = s
        .tools
        .start
        .min(s.tools.recent.len().saturating_sub(1) / 8 * 8);
    true
}

fn choose(s: &mut Deck, id: u64, kind: usize, paths: Vec<PathBuf>) {
    if paths.iter().any(|p| !p.is_file()) {
        s.status = t!("media-choose-new").into();
        return;
    }

    let mut recent = s.tools.recent.clone();
    if kind == kinds::IMAGE
        && let Some(p) = paths.first()
    {
        remember(&mut recent, p.clone())
    }
    if persist(s, Default::default(), recent) {
        s.tools.assign(id, kind, paths);
        save(s);
        s.tools.browsing = false;
        s.tools.start = 0
    }
}

pub fn forget(s: &mut Deck, index: Option<usize>) {
    let mut recent = s.tools.recent.clone();
    if let Some(n) = index {
        if n >= recent.len() {
            return;
        }
        recent.remove(n);
    } else {
        recent.clear()
    }
    if persist(s, s.tools.sources.clone(), recent) && s.tools.recent.is_empty() {
        s.tools.browsing = false;
    }
}

pub fn pick(s: &mut Deck, tx: &mut Tx, kind: usize) {
    let id = selected_id(s);
    s.status.clear();
    let mut extensions = vec!["png", "jpg", "jpeg", "webp", "gif"];
    if kind == kinds::IMAGE {
        extensions.extend(["mp4", "m4v", "mov"])
    }
    let options = rune::FileDialogOptions {
        title: if kind == kinds::IMAGE {
            t!("media-choose-file-title")
        } else {
            t!("media-choose-images-title")
        }
        .into(),
        filters: vec![(
            if kind == kinds::IMAGE {
                t!("media-images-and-videos")
            } else {
                t!("media-images")
            }
            .into(),
            extensions.into_iter().map(String::from).collect(),
        )],
        ..Default::default()
    };
    if kind == kinds::IMAGE {
        tx.open_file(options, move |s: &mut Deck, result, _| match result {
            Ok(Some(path)) => choose(s, id, 21, vec![path]),
            Ok(None) => (),
            Err(_) => s.status = t!("media-no-picker").into(),
        })
    } else {
        tx.open_files(options, move |s: &mut Deck, result, _| match result {
            Ok(Some(paths)) if !paths.is_empty() => choose(s, id, 22, paths),
            Ok(_) => (),
            Err(_) => s.status = t!("media-no-picker").into(),
        })
    }
}

fn short(path: &std::path::Path, n: usize) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if name.chars().count() <= n {
        return name.into_owned();
    }
    let suffix = name
        .chars()
        .skip(name.chars().count() - 4)
        .collect::<String>();
    format!("{}…{suffix}", name.chars().take(n - 5).collect::<String>())
}

pub fn source(s: &Deck, kind: usize, k: &Kit) -> El {
    let files = s.tools.paths(selected_id(s));
    let mut actions = row().gap(8.).center_y();
    if !files.is_empty() {
        actions = actions.child(
            controls::button(t!("common-clear"))
                .on_press(move |s: &mut Deck| choose(s, selected_id(s), kind, Vec::new()))
                .build(k)
                .clickable()
                .key("clear-media"),
        )
    }
    if kind == kinds::IMAGE && !s.tools.recent.is_empty() {
        actions = actions.child(
            controls::button(t!("media-recent", count = s.tools.recent.len()))
                .on_press(|s: &mut Deck| {
                    s.tools.browsing = true;
                    s.tools.start = 0
                })
                .build(k)
                .clickable()
                .key("recent"),
        )
    }
    let button = if !files.is_empty() {
        t!("commands-replace")
    } else if kind == kinds::IMAGE {
        t!("media-choose-file")
    } else {
        t!("media-choose-images")
    };
    actions = actions.child(
        controls::button(button)
            .variant(ButtonVariant::Contrast)
            .on_press(move |s: &mut Deck, tx: &mut Tx| pick(s, tx, kind))
            .build(k)
            .clickable()
            .key("choose-file"),
    );
    let info = match files.first() {
        None if kind == kinds::IMAGE => t!("media-formats").into(),
        None => t!("media-choose-several", key = setup::MOD),
        Some(p) if !p.is_file() => t!("media-choose-replacement").into(),
        Some(p) if files.len() == 1 => short(p, 28),
        Some(_) => t!("media-images-chosen", count = files.len()),
    };
    setting(
        if kind == kinds::IMAGE {
            t!("media-image-or-video")
        } else {
            t!("media-slideshow-images")
        },
        &info,
        actions,
    )
}

pub fn history(s: &Deck, w: f32, k: &Kit) -> El {
    let mut head = row()
        .w(w)
        .center_y()
        .flex_wrap()
        .gap(8.)
        .child(body(t!("media-recent-title")))
        .child(el().grow(1.));
    let count = s.tools.recent.len();
    if count > 8 {
        head = head
            .child(
                controls::button(t!("common-previous"))
                    .on_press(|s: &mut Deck| {
                        s.tools.start = if s.tools.start == 0 {
                            (s.tools.recent.len() - 1) / 8 * 8
                        } else {
                            s.tools.start - 8
                        }
                    })
                    .build(k)
                    .clickable(),
            )
            .child(muted(format!(
                "{} / {}",
                s.tools.start / 8 + 1,
                count.div_ceil(8)
            )))
            .child(
                controls::button(t!("common-next"))
                    .on_press(|s: &mut Deck| {
                        s.tools.start = if s.tools.start + 8 >= s.tools.recent.len() {
                            0
                        } else {
                            s.tools.start + 8
                        }
                    })
                    .build(k)
                    .clickable(),
            )
    }
    if count > 0 {
        head = head.child(controls::hold(
            k,
            t!("media-hold-to-clear"),
            "clear-history",
            |s| forget(s, None),
        ))
    }
    head = head.child(
        controls::button(t!("common-done"))
            .on_press(|s: &mut Deck| s.tools.browsing = false)
            .build(k)
            .clickable(),
    );
    let mut grid = col().gap(8.).child(head);
    if count == 0 {
        return grid.child(
            el().size(w, 120.)
                .center()
                .child(muted(t!("media-recent-empty"))),
        );
    }
    let width = (w - 8.) / 2.;
    let mut posters = s.tools.posters.borrow_mut();
    posters.retain(|p, _| {
        s.tools.recent[s.tools.start..]
            .iter()
            .take(8)
            .any(|q| q == p)
    });
    for (line, paths) in s.tools.recent[s.tools.start..]
        .chunks(4)
        .take(2)
        .enumerate()
    {
        let mut tiles = row().gap(10.);
        for (j, p) in paths.iter().enumerate() {
            let n = s.tools.start + 4 * line + j;
            let selected = s.tools.paths(selected_id(s)).first() == Some(p);
            let mut preview = el()
                .size(width - 12., 48.)
                .center()
                .radius(5.)
                .fill(ink(0.18));
            if !p.is_file() {
                preview = preview.child(muted(t!("media-missing")))
            } else if is_movie(p) {
                let strip = posters.entry(p.clone()).or_insert_with(|| poster(p));
                if let Some(frame) = strip.frames().iter().find(|f| f.is_ready()) {
                    preview = preview.pixels_fit(frame.pixels(), SurfaceFit::Fill);
                } else {
                    preview = preview.child(if strip.is_done() {
                        muted(t!("media-video"))
                    } else {
                        flair::bone(width - 12., 48., n as f32 * 0.3)
                    })
                }
                preview = preview.child(
                    el().absolute(5., 21.)
                        .size(22., 22.)
                        .center()
                        .radius(11.)
                        .fill(ink(0.13).alpha(0.8))
                        .child(icons::symbol("play", 14., ink(1.))),
                );
            } else if let Some(cache) = &s.tools.images {
                let image = s.tools.image(cache, p, true);
                if image.size().is_some() {
                    preview = preview.pixels_fit(image.pixels(), SurfaceFit::Fit)
                } else {
                    preview = preview.child(if image.error().is_some() {
                        muted(t!("common-unavailable"))
                    } else {
                        flair::bone(width - 12., 48., n as f32 * 0.3)
                    })
                }
            }
            let path = p.clone();
            let thumb = col()
                .size(width, 88.)
                .center()
                .gap(4.)
                .radius(9.)
                .fill(ink(0.275))
                .border(
                    if selected { 2. } else { 1. },
                    if selected { ink(1.) } else { ink(0.36) },
                )
                .child(
                    preview
                        .key(format!("reuse-{n}"))
                        .focusable(true)
                        .cursor(rune::Cursor::Pointer)
                        .hover(ink(1.).alpha(0.1))
                        .press(ink(1.).alpha(0.2))
                        .feedback()
                        .on_press(move |s: &mut Deck| {
                            choose(s, selected_id(s), 21, vec![path.clone()])
                        }),
                )
                .child(
                    row()
                        .w(width - 12.)
                        .center_y()
                        .justify_between()
                        .child(muted(short(p, if width < 180. { 11 } else { 16 })))
                        .child(
                            controls::button("×")
                                .on_press(move |s: &mut Deck| forget(s, Some(n)))
                                .build(k)
                                .clickable()
                                .key(format!("forget-{n}")),
                        ),
                );
            tiles = tiles.child(thumb)
        }
        grid = grid.child(tiles)
    }
    grid.child(muted(t!("media-recent-help")).w_full().wrap())
}

fn poster(path: &std::path::Path) -> rune::Thumbnails {
    rune::Thumbnails::request(path)
        .times([0.75, 0.])
        .max_size(360)
        .start()
}

pub fn gallery(
    s: &Deck,
    kind: usize,
    w: f32,
    h: f32,
    u: f32,
    preview: bool,
    mode: u8,
    id: u64,
) -> El {
    let base = el().size(w, h).center().radius(16. * u).fill(ink(0.2));
    let count = s.tools.paths(id).len();
    let base = if kind == kinds::SLIDESHOW && !preview && count > 1 {
        gesture(base.label(t!("media-next-picture")), u, move |s| {
            // Counted on from here, so that it stays one ahead of the clock.
            let next = (s.sessions.number(id) + 1) % count as i32;
            instruments::Sessions::set_number(s, id, next)
        })
        .key(format!("slides-{id}"))
    } else {
        base
    };
    if kind == kinds::IMAGE
        && let Some(video) = s.tools.clip(id)
    {
        if matches!(video.player.state(), rune::PlayerState::Failed(_)) {
            return base.child(label(t!("media-no-video"), 20. * u, ink(0.8)));
        }
        let player = video.surface(playback::borrows(s), base, w, h, mode == 1, u);
        if preview {
            return player;
        }
        return crate::playback::overlay_controls(s, video, player, w, h, u);
    }
    let i = if kind == kinds::IMAGE {
        0
    } else {
        let turned = s.sessions.number(id).max(0) as usize;
        (Local::now().timestamp() as usize / [10, 5, 30][mode as usize] + turned) % count.max(1)
    };
    if let Some(path) = s.tools.paths(id).get(i)
        && let Some(cache) = &s.tools.images
    {
        let image = s.tools.image(cache, path, false);
        if image.error().is_some() {
            return base.child(label(t!("media-no-image"), 20. * u, ink(0.8)));
        }
        if image.size().is_some() {
            return base.pixels_fit(
                image.pixels(),
                if kind == kinds::IMAGE && mode == 1 {
                    SurfaceFit::Fill
                } else {
                    SurfaceFit::Fit
                },
            );
        }
        return base.child(flair::bone(w, h, 0.));
    }
    base.child(
        col()
            .center()
            .gap(10. * u)
            .child(icons::symbol(
                if kind == kinds::IMAGE {
                    "play"
                } else {
                    "files"
                },
                64. * u,
                ink(0.86),
            ))
            .child(label(
                if kind == kinds::IMAGE {
                    t!("media-choose-in-settings")
                } else {
                    t!("media-choose-images-in-settings")
                },
                21. * u,
                ink(0.8),
            )),
    )
}

/// The rows of keys. ⇧ is Shift, ␣ the space bar, ⌫ deletes and ⏎ is Enter.
fn key_rows(mode: u8) -> Vec<&'static str> {
    if mode == 1 {
        return vec!["1234567890", "⇧,.-␣⌫⏎"];
    }
    let (top, home) = match mode {
        2 => ("qwertyuiopå", "asdfghjklæø"),
        3 => ("qwertyuiopå", "asdfghjkløæ"),
        4 => ("qwertyuiopå", "asdfghjklöä"),
        _ => ("qwertyuiop", "asdfghjkl"),
    };
    vec!["1234567890", top, home, "⇧zxcvbnm⌫", ",.␣-?'⏎"]
}

/// What a key writes while Shift is on.
fn shifted(key: char) -> char {
    match key {
        '1' => '!',
        '2' => '@',
        '3' => '#',
        '4' => '$',
        '5' => '%',
        '6' => '&',
        '7' => '/',
        '8' => '(',
        '9' => ')',
        '0' => '=',
        ',' => ';',
        '.' => ':',
        '-' => '_',
        '?' => '+',
        '\'' => '"',
        _ => key.to_uppercase().next().unwrap_or(key),
    }
}

/// The side of a key, and the space to the next.
const KEY: f32 = sheet::TOUCH;
const SPACE: f32 = 6.;

/// How wide a row with so many keys is.
fn keys_wide(count: usize) -> f32 {
    count as f32 * (KEY + SPACE) - SPACE
}

/// How wide the keys of a row are, so that wide ones fill the keyboard.
fn key_widths(chars: &str, whole: f32) -> Vec<f32> {
    let wide = |key: char| "⇧␣⌫⏎".contains(key);
    let count = chars.chars().count();
    let more = chars.chars().filter(|k| wide(*k)).count().max(1) as f32;
    let spare = (whole - keys_wide(count)).max(0.) / more;
    let all = chars.chars();
    all.map(|k| KEY + if wide(k) { spare } else { 0. })
        .collect()
}

/// Why neither keys nor the pointer would do anything, instead of controls that stay silent.
fn blocked(why: &str, w: f32, h: f32) -> El {
    let u = (w / 360.).min(h / 270.).min(1.6);
    let lines = pen::wrap_all(why, 22. * u, w * 0.9);
    let lines = lines.into_iter().map(|line| label(line, 22. * u, ink(0.9)));
    let page = col().size(w, h).center().gap(4. * u).radius(20. * u);
    gesture(page.children(lines).label(why.to_owned()), u, |_| {
        input::ask()
    })
}

pub fn keyboard(s: &Deck, w: f32, h: f32, preview: bool, mode: u8) -> El {
    if let Some(why) = input::missing().filter(|_| !preview) {
        return blocked(why, w, h);
    }
    let rows = key_rows(mode);
    let whole = keys_wide(if mode >= 2 { 11 } else { 10 });
    let u = (w / (whole + 8.)).min(h / (keys_wide(rows.len()) + 8.));
    let mut board = col().center().gap(SPACE * u);
    for chars in rows {
        let mut line = row().gap(SPACE * u).center();
        for (key, width) in chars.chars().zip(key_widths(chars, whole)) {
            let caption = match key {
                '⇧' => t!("media-shift").into(),
                '␣' => t!("media-space").into(),
                '⏎' => "↵".into(),
                '⌫' => "⌫".into(),
                _ if s.tools.shift => shifted(key).to_string(),
                _ => key.to_string(),
            };
            let keycap = el()
                .size(width * u, KEY * u)
                .radius(11. * u)
                .center()
                .fill(if key == '⇧' && s.tools.shift {
                    tint(s)
                } else {
                    ink(0.315)
                })
                .press(ink(0.52))
                .feedback()
                .child(label(
                    &caption,
                    small_enough(&caption, 23. * u, (width - 10.) * u),
                    ink(0.99),
                ));
            line = line.child(if preview {
                keycap
            } else {
                gesture(keycap, u, move |s| {
                    match key {
                        '⇧' => {
                            s.tools.shift = !s.tools.shift;
                            return;
                        }
                        '␣' => input::key(input::Key::Space),
                        '⌫' => input::key(input::Key::Delete),
                        '⏎' => input::key(input::Key::Enter),
                        _ if s.tools.shift => input::letter(shifted(key)),
                        _ => input::letter(key),
                    }
                    s.tools.shift = false;
                })
            })
        }
        board = board.child(line)
    }
    board
}

/// Whole steps of the pointer. What is left stays in `rest`, so a slow finger moves it too.
fn steps(rest: &mut f32, by: f32) -> i32 {
    *rest += by;
    let whole = rest.trunc();
    *rest -= whole;
    whole as i32
}

/// A finger that moved less than this only taps.
const TAP: f32 = 6.;
/// How far a finger goes for one notch of the wheel.
const NOTCH: f32 = 24.;

pub fn pad(w: f32, h: f32, u: f32, preview: bool, mode: u8) -> El {
    if let Some(why) = input::missing().filter(|_| !preview) {
        return blocked(why, w, h);
    }
    let speed = [1.6, 0.8, 2.4][mode as usize];
    // The strip at the right scrolls.
    let (high, strip) = (h - 97. * u, KEY * u);
    let mut pad = el()
        .size(w - 22. * u - strip, high)
        .radius(20. * u)
        .fill(ink(0.24))
        .center()
        .child(label(t!("widgets-touchpad"), 20. * u, ink(0.65)));
    if !preview {
        pad = pad
            .cursor(rune::Cursor::Grab)
            .hover(ink(0.35))
            .press(ink(0.41))
            .on_drag(move |_: &mut Deck, d, _| {
                if d.cancelled || d.escaped {
                    return;
                }
                if d.data == 0. {
                    if d.dx.hypot(d.dy) < TAP {
                        // A click by a mouse would land here again, without end.
                        if d.touch() && matches!(d.phase, rune::Phase::Up) {
                            input::click(false)
                        }
                        return;
                    }
                    // The pointer starts where it is, without a jump.
                    d.data = 1.;
                    d.data_xy = [d.dx, d.dy]
                }
                let [dx, dy] = [d.dx - d.data_xy[0], d.dy - d.data_xy[1]];
                d.data_xy = [d.dx, d.dy];
                let [x, y, ..] = &mut d.data_rect;
                let (x, y) = (steps(x, dx * speed), steps(y, dy * speed));
                if x != 0 || y != 0 {
                    input::move_by(x, y)
                }
            })
            .touch_drags_at_once()
    }
    let mut wheel = col()
        .size(strip, high)
        .radius(20. * u)
        .fill(ink(0.24))
        .center()
        .gap(high * 0.3)
        .label(t!("media-scroll"))
        .children(["↑", "↓"].map(|way| label(way, 24. * u, ink(0.65))));
    if !preview {
        wheel = wheel
            .cursor(rune::Cursor::Grab)
            .hover(ink(0.35))
            .press(ink(0.41))
            .on_drag(move |_: &mut Deck, d, _| {
                if d.cancelled || d.escaped {
                    return;
                }
                let moved = d.dy - d.data;
                d.data = d.dy;
                // The page follows the finger, as on a phone.
                let notches = steps(&mut d.data_rect[0], moved / NOTCH);
                if notches != 0 {
                    input::scroll(notches)
                }
            })
            .touch_drags_at_once()
    }
    let mut buttons = row().gap(8. * u);
    for right in [false, true] {
        let b = el()
            .size((w - 22. * u) / 2., KEY * u)
            .center()
            .radius(14. * u)
            .fill(ink(0.31))
            .press(ink(0.43))
            .feedback()
            .child(label(
                if right {
                    t!("media-right-click")
                } else {
                    t!("media-click")
                },
                17. * u,
                ink(0.9),
            ));
        buttons = buttons.child(if preview {
            b
        } else {
            gesture(b, u, move |_| input::click(right))
        })
    }
    let pads = row().gap(8. * u).child(pad).child(wheel);
    col().center().gap(9. * u).child(pads).child(buttons)
}

pub fn recent_scene(s: &mut Deck) {
    layout::media_scene(s);
    s.tools.browsing = true;
    s.tools.recent = [
        "target/seek-check.mp4",
        "sample.png",
        "tools.png",
        "clock.png",
        "theme.png",
        "card.png",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect();
    let cache = ImageCache::new(std::sync::Arc::new(|| {}));
    for path in &s.tools.recent {
        if is_movie(path) {
            s.tools
                .posters
                .borrow_mut()
                .insert(path.clone(), poster(path));
        } else {
            let _ = s.tools.image(&cache, path, true);
        }
    }
    std::thread::sleep(Duration::from_millis(1000));
    s.tools.images = Some(cache);
}

pub fn wallpaper_settings(s: &Deck, k: &Kit) -> El {
    let file = s.tools.paths(WALLPAPER).first();
    let mut actions = row().center_y().gap(8.);
    let title = if let Some(path) = file {
        actions = actions
            .child(controls::choice(
                k,
                "wallpaper-dim",
                &[t!("media-original"), t!("media-dim"), t!("common-dark")],
                s.options.ground as usize,
                |s, n| s.options.ground = n as u8,
            ))
            .child(
                controls::button(t!("common-clear"))
                    .on_press(|s: &mut Deck| {
                        s.tools.media.remove(&WALLPAPER);
                        s.options.ground = 0;
                        save(s)
                    })
                    .build(k)
                    .clickable(),
            );
        if !path.is_file()
            || s.tools
                .clip(WALLPAPER)
                .is_some_and(|v| matches!(v.player.state(), rune::PlayerState::Failed(_)))
        {
            t!("media-file-unavailable").into()
        } else {
            short(path, 18)
        }
    } else {
        actions = actions.child(controls::choice(
            k,
            "wallpaper-solid",
            &[t!("media-black"), t!("media-graphite")],
            (s.options.ground != 0) as usize,
            |s, n| s.options.ground = n as u8,
        ));
        t!("media-background").into()
    };
    actions = actions.child(
        controls::button(if file.is_some() {
            t!("commands-replace")
        } else {
            t!("media-image-or-video")
        })
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            s.status.clear();
            tx.open_file(
                rune::FileDialogOptions {
                    title: t!("media-choose-background").into(),
                    filters: vec![(
                        t!("media-images-and-videos").into(),
                        ["png", "jpg", "jpeg", "webp", "mp4", "mov", "m4v"]
                            .map(String::from)
                            .to_vec(),
                    )],
                    ..Default::default()
                },
                |s: &mut Deck, result, _| match result {
                    Ok(Some(path)) => {
                        s.tools.assign(WALLPAPER, kinds::IMAGE, vec![path]);
                        s.options.ground = 1;
                        save(s)
                    }
                    Ok(None) => (),
                    Err(_) => s.status = t!("media-no-picker").into(),
                },
            )
        })
        .build(k)
        .clickable()
        .key("choose-background"),
    );
    setting(&title, "", actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_media() {
        let mut s = init();
        let a = PathBuf::from("a.png");
        let b = PathBuf::from("b.mp4");
        s.tools.sources[0].push(a.clone());
        let old = serde_json::to_vec(&s.tools.sources).unwrap();
        let (sources, mut history) = decode_gallery(&old).unwrap();
        remember(&mut history, b.clone());
        remember(&mut history, a.clone());
        assert_eq!(history, [a, b]);
        let bytes = serde_json::to_vec(&(sources.clone(), history.clone())).unwrap();
        assert_eq!(
            decode_gallery(&bytes),
            Some((sources.clone(), history.clone()))
        );
        s.tools.recent = history;
        forget(&mut s, Some(0));
        assert_eq!(s.tools.recent.len(), 1);
        forget(&mut s, None);
        assert_eq!(s.tools.recent, [] as [std::path::PathBuf; 0]);
        assert_eq!(s.tools.sources, sources);
    }

    #[test]
    fn a_slow_finger_moves_the_pointer() {
        let mut rest = 0.;
        let moved: i32 = (0..10).map(|_| steps(&mut rest, 0.4)).sum();
        assert_eq!(moved, 4);
        let back: i32 = (0..10).map(|_| steps(&mut rest, -0.4)).sum();
        assert_eq!(back, -4);
    }

    #[test]
    fn every_row_fills_the_keyboard() {
        for mode in 0..5 {
            let whole = keys_wide(if mode >= 2 { 11 } else { 10 });
            let rows = key_rows(mode);
            assert!(rows.last().unwrap().ends_with('⏎'));
            for chars in rows {
                let widths = key_widths(chars, whole);
                let gaps = SPACE * (widths.len() - 1) as f32;
                let wide = widths.iter().sum::<f32>() + gaps;
                assert!(wide <= whole + 0.1 && widths.iter().all(|w| *w >= KEY));
                if chars.contains(['⇧', '⏎']) {
                    assert!((wide - whole).abs() < 0.1, "{chars}")
                }
            }
        }
        assert_eq!([shifted('1'), shifted('æ'), shifted('.')], ['!', 'Æ', ':']);
    }
}
