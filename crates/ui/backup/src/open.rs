//! What is inside a file, and what to take from it.
use super::*;
use backup::{File, Opened, Way, Wrong};

fn close(s: &mut Deck) {
    s.backup.open = None
}

/// What fits a file: screens to share cannot replace a profile.
pub fn ways(file: &File) -> &'static [Way] {
    if !file.whole() {
        &[Way::Screens]
    } else if file.everything || file.old {
        &[Way::Profiles, Way::Screens, Way::Replace]
    } else {
        &[Way::Profiles, Way::Screens]
    }
}

pub fn dialog(s: &Deck, k: &Kit, w: f32, h: f32, layer: &mut Vec<El>) {
    if s.panel != BACKUP || s.access.viewer {
        return;
    }
    let Some(o) = &s.backup.open else { return };
    match &o.file {
        Ok(file) => inside(s, k, o, file, (w, h), layer),
        Err(wrong) => refuse(k, &o.name, wrong, w, layer),
    }
}

/// A file that cannot be used, and what to do about it.
fn refuse(k: &Kit, name: &str, wrong: &Wrong, w: f32, layer: &mut Vec<El>) {
    let current = env!("CARGO_PKG_VERSION");
    let (title, text) = match wrong {
        Wrong::Newer(version) if version.is_empty() => {
            (t!("backup-newer"), t!("backup-newer-unnamed").to_owned())
        }
        Wrong::Newer(version) => (
            t!("backup-newer"),
            t!(
                "backup-newer-help",
                version = version.as_str(),
                current = current
            ),
        ),
        Wrong::Unreadable => (t!("backup-bad"), t!("backup-unreadable-help", name = name)),
        Wrong::TooLarge => (t!("backup-bad"), t!("backup-too-large", name = name)),
        Wrong::NotMargo => (t!("backup-bad"), t!("backup-not-margo", name = name)),
        Wrong::Damaged => (t!("backup-bad"), t!("backup-damaged", name = name)),
    };
    let next = if matches!(wrong, Wrong::Newer(_)) {
        sure(
            k,
            "backup-updates",
            t!("backup-go-updates"),
            ButtonVariant::Contrast,
            |s, _| {
                close(s);
                s.panel = UPDATES
            },
        )
    } else {
        sure(
            k,
            "backup-another-file",
            t!("backup-another-file"),
            ButtonVariant::Contrast,
            unpack::choose,
        )
    };
    controls::alert("backup-wrong", title, 480_f32.min(w - 48.))
        .on_close(close)
        .child(body(text).w_full().wrap())
        .child(body(t!("backup-nothing-changed")).w_full().wrap())
        .child(
            controls::footer()
                .child(
                    button(
                        k,
                        "backup-cancel",
                        t!("common-cancel"),
                        ButtonVariant::Neutral,
                    )
                    .on_press(close),
                )
                .child(next),
        )
        .build(k, layer)
}

fn summary(o: &Opened, file: &File) -> String {
    let screens = t!("themes-screens", count = file.screens());
    let holds = if file.profiles.len() == 1 && file.whole() {
        t!("backup-from-one", screens = screens)
    } else if file.whole() {
        let profiles = t!("backup-profiles", count = file.profiles.len());
        t!("backup-holds", profiles = profiles, screens = screens)
    } else {
        t!("backup-holds-screens", screens = screens)
    };
    let day = release_ui::date(file.saved).filter(|_| file.saved != 0);
    let name = match day {
        Some(day) => t!(
            "backup-file",
            name = o.name.as_str(),
            day = day.written(t!("dates-day-month")),
            year = day.format("%Y").to_string()
        ),
        None => t!("backup-file-undated", name = o.name.as_str()),
    };
    format!("{name} {holds}")
}

fn opened(s: &mut Deck) -> Option<&mut Opened> {
    s.backup.open.as_mut()
}

fn tick_profile(s: &mut Deck, i: usize) {
    if let Some(o) = opened(s)
        && !o.parts.remove(&i)
    {
        o.parts.insert(i);
    }
}

fn tick_screen(s: &mut Deck, i: usize, page: Option<usize>) {
    let Some(o) = opened(s) else { return };
    let all: BTreeSet<_> = match page {
        Some(page) => [(i, page)].into(),
        None => (0..o.decks[i].layouts.len()).map(|p| (i, p)).collect(),
    };
    if all.is_subset(&o.screens) {
        o.screens.retain(|c| !all.contains(c))
    } else {
        o.screens.extend(all)
    }
}

/// What will be empty when this way is taken.
fn lost(o: &Opened) -> [usize; 3] {
    let taken = |(at, _): &(&(usize, usize), &[usize; 3])| match o.way {
        Way::Profiles => o.parts.contains(&at.0),
        Way::Screens => o.screens.contains(at),
        Way::Replace => true,
    };
    let counts = o.lost.iter().filter(taken).map(|(_, n)| n);
    counts.fold([0; 3], |a, n| std::array::from_fn(|i| a[i] + n[i]))
}

fn hint(text: String) -> El {
    row()
        .w_full()
        .px(12.)
        .py(10.)
        .gap(10.)
        .radius(10.)
        .fill(ui(0.33))
        .child(notices::Level::Info.icon())
        .child(body(text).min_w(0.).grow(1.).shrink().wrap())
}

fn inside(s: &Deck, k: &Kit, o: &Opened, file: &File, (w, h): (f32, f32), layer: &mut Vec<El>) {
    let width = 720_f32.min(w - 48.);
    let inner = width - 32.;
    let mine = &s.profiles.book.profiles[s.profiles.current].name;
    let groups: Vec<_> = file
        .profiles
        .iter()
        .zip(&o.decks)
        .enumerate()
        .map(|(i, (part, deck))| Group {
            key: format!("in-{i}"),
            name: if part.name.is_empty() {
                t!("profiles-imported")
            } else {
                &part.name
            },
            used: false,
            broken: false,
            deck: Some(deck),
        })
        .collect();
    let list = |inside: El| {
        col()
            .w_full()
            .max_h((h - 400.).clamp(130., 420.))
            .key("backup-inside")
            .scroll(rune::ScrollSpec::default())
            .child(inside)
    };
    let mut content = col()
        .w_full()
        .gap(12.)
        .child(muted(summary(o, file)).w_full().wrap());
    let ways = ways(file);
    if ways.len() > 1 {
        let names: Vec<_> = ways
            .iter()
            .map(|way| match way {
                Way::Profiles => t!("backup-add-profiles"),
                Way::Screens => t!("backup-add-screens"),
                Way::Replace if file.old => t!("backup-replace-profile"),
                Way::Replace => t!("backup-replace"),
            })
            .collect();
        content = content.child(
            controls::segments(&names, ways.iter().position(|way| *way == o.way))
                .width(None)
                .on_pick(move |s: &mut Deck, i: usize, _: &mut Tx| {
                    if let Some(o) = opened(s) {
                        o.way = ways[i]
                    }
                })
                .build(k)
                .clickable()
                .key("backup-way"),
        )
    }
    let go = match o.way {
        Way::Profiles => {
            content = content
                .child(list(choose::cards(
                    &groups,
                    inner,
                    Some((&o.parts, tick_profile)),
                )))
                .child(muted(t!("backup-add-profiles-help")).w_full().wrap());
            match o.parts.len() {
                0 => waiting(k, "backup-add", t!("backup-choose-profile")),
                n => sure(
                    k,
                    "backup-add",
                    &t!("backup-add-count", count = n),
                    ButtonVariant::Contrast,
                    add_profiles,
                ),
            }
        }
        Way::Screens => {
            content = content
                .child(choose::counter(
                    k,
                    "file",
                    (o.screens.len(), file.screens()),
                    |s| {
                        if let Some(o) = opened(s) {
                            let all = o.decks.iter().enumerate();
                            o.screens = all
                                .flat_map(|(i, d)| (0..d.layouts.len()).map(move |p| (i, p)))
                                .collect()
                        }
                    },
                    |s| {
                        if let Some(o) = opened(s) {
                            o.screens.clear()
                        }
                    },
                ))
                .child(list(choose::screens(
                    "file",
                    &groups,
                    inner,
                    &o.screens,
                    tick_screen,
                )))
                .child(
                    muted(if s.profiles.book.profiles.len() > 1 {
                        t!("backup-add-screens-help", name = mine.as_str())
                    } else {
                        t!("backup-add-screens-one").to_owned()
                    })
                    .w_full()
                    .wrap(),
                );
            match o.screens.len() {
                0 => waiting(k, "backup-add", t!("themes-choose-screen")),
                n => sure(
                    k,
                    "backup-add",
                    &t!("backup-add-screens-count", count = n),
                    ButtonVariant::Contrast,
                    add_screens,
                ),
            }
        }
        Way::Replace => {
            let warning = if file.old {
                t!("backup-replaces-one", name = mine.as_str())
            } else {
                t!(
                    "backup-replaces",
                    mine = s.profiles.book.profiles.len(),
                    count = file.profiles.len()
                )
            };
            content = content
                .child(
                    body(warning)
                        .color(notices::Level::Error.color())
                        .w_full()
                        .wrap(),
                )
                .child(hint(t!("backup-keeps-copy").into()));
            let name = if file.old {
                t!("backup-replace-named", name = mine.as_str())
            } else {
                t!("backup-replace").to_owned()
            };
            sure(k, "backup-add", &name, ButtonVariant::Danger, replace)
        }
    };
    let [pictures, buttons, left] = lost(o);
    let missing = (pictures > 0).then(|| hint(t!("backup-missing", count = pictures)));
    let left = (left > 0).then(|| hint(t!("backup-left", count = left)));
    let unset = (buttons > 0).then(|| hint(t!("backup-buttons", count = buttons)));
    let cancel = button(
        k,
        "backup-cancel",
        t!("common-cancel"),
        ButtonVariant::Neutral,
    )
    .on_press(close);
    controls::dialog("backup-inside-dialog", t!("backup-take"), width)
        .on_close(close)
        .child(content.children(missing).children(left).children(unset))
        .child(controls::footer().flex_wrap().child(cancel).child(go))
        .build(k, layer)
}

fn add_profiles(s: &mut Deck, _: &mut Tx) {
    let Some(o) = s.backup.open.take() else {
        return;
    };
    let Ok(file) = &o.file else { return };
    s.backup.note = Some(match unpack::add_profiles(s, file, &o.parts) {
        Ok(()) => Note::Added(t!("backup-profiles-added", count = o.parts.len())),
        Err(_) => Note::NotAdded,
    })
}

fn add_screens(s: &mut Deck, _: &mut Tx) {
    let Some(o) = s.backup.open.take() else {
        return;
    };
    let Ok(file) = &o.file else { return };
    s.backup.note = Some(match unpack::add_screens(s, file, &o.screens) {
        Ok(()) => Note::Added(t!("backup-screens-added", count = o.screens.len())),
        Err(_) => Note::NotAdded,
    })
}

fn replace(s: &mut Deck, tx: &mut Tx) {
    let Some(o) = s.backup.open.take() else {
        return;
    };
    let Ok(file) = &o.file else { return };
    let Some(settings) = s.release.free().map(std::path::Path::to_owned) else {
        s.backup.note = Some(Note::Busy);
        return;
    };
    let ready = unpack::prepare(s, file, &settings).is_ok() && s.release.swap_in();
    if ready && release_ui::again(tx) {
        access::audit(s, "replace settings", "backup");
        return;
    }
    s.release.stay();
    s.backup.note = Some(Note::NotReplaced)
}
