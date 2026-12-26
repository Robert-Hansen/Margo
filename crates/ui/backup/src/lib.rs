//! The page that saves screens and profiles to a file and brings them back.
mod choose;
mod open;
pub mod scenes;

pub use open::dialog;

use backup::{Known, Note, Undo, What};
use choose::Group;
use controls::{Feedback, body, group, muted, setting};
use margo_ui_profiles::*;
use margo_ui_release as release_ui;
use rune::{El, Tx, col, el, row, text};
use rune_kit::{ButtonVariant, Kit};
use std::collections::BTreeSet;

/// Reads the other profiles while the page is open, and forgets everything after it.
pub fn settle(s: &mut Deck) -> bool {
    if s.panel != BACKUP || s.access.viewer {
        let used = s.backup.seen.is_some() || s.backup.open.is_some() || s.backup.note.is_some();
        if used {
            s.backup = Default::default()
        }
        return used;
    }
    let ids: Vec<u64> = s.profiles.ids().collect();
    let now = (s.profile, ids);
    if s.backup.seen.as_ref() == Some(&now) {
        return false;
    }
    s.backup.known = now
        .1
        .iter()
        .filter(|id| **id != s.profile)
        .map(|&id| {
            let deck = backup::intact(id).then(|| {
                let mut deck = Box::new(deck::glance(id));
                deck.data = s.data.clone();
                deck
            });
            Known { id, deck }
        })
        .collect();
    s.backup.seen = Some(now);
    true
}

fn button(k: &Kit, key: &str, name: &str, variant: ButtonVariant) -> El {
    controls::button(name)
        .variant(variant)
        .on_press(|_: &mut Deck| {})
        .build(k)
        .clickable()
        .key(key.to_owned())
}

fn sure(k: &Kit, key: &str, name: &str, variant: ButtonVariant, act: fn(&mut Deck, &mut Tx)) -> El {
    button(k, key, name, variant).on_press(act)
}

/// A button that says why it cannot be pressed.
fn waiting(k: &Kit, key: &str, name: &str) -> El {
    let button = controls::button(name).variant(ButtonVariant::Contrast);
    controls::constrained(button, k, true, name).key(key.to_owned())
}

/// Every profile, with a deck when it can be read.
fn groups(s: &Deck) -> Vec<Group<'_>> {
    let all = s.profiles.book.profiles.iter();
    all.map(|p| {
        let known = s.backup.known.iter().find(|k| k.id == p.id);
        Group {
            key: p.id.to_string(),
            name: &p.name,
            used: p.id == s.profile,
            broken: known.is_some_and(|k| k.deck.is_none()),
            deck: if p.id == s.profile {
                Some(s)
            } else {
                known.and_then(|k| k.deck.as_deref())
            },
        }
    })
    .collect()
}

/// The chosen screens that are still there.
fn chosen(s: &Deck, groups: &[Group]) -> BTreeSet<(usize, usize)> {
    let ids: Vec<u64> = s.profiles.ids().collect();
    let place = |(id, page): &(u64, usize)| {
        let i = ids.iter().position(|other| other == id)?;
        (*page < groups[i].screens()).then_some((i, *page))
    };
    s.backup.chosen.iter().filter_map(place).collect()
}

/// Ticks one screen, or all of a profile when some are missing.
fn toggle(s: &mut Deck, i: usize, page: Option<usize>) {
    let ids: Vec<u64> = s.profiles.ids().collect();
    let pages = match page {
        Some(page) => page..page + 1,
        None => 0..groups(s)[i].screens(),
    };
    let all: BTreeSet<_> = pages.map(|page| (ids[i], page)).collect();
    if all.is_subset(&s.backup.chosen) {
        s.backup.chosen.retain(|c| !all.contains(c))
    } else {
        s.backup.chosen.extend(all)
    }
}

fn choose_all(s: &mut Deck) {
    for i in 0..s.profiles.book.profiles.len() {
        let ids: Vec<u64> = s.profiles.ids().collect();
        let count = groups(s)[i].screens();
        let all = (0..count).map(|page| (ids[i], page));
        s.backup.chosen.extend(all.collect::<Vec<_>>())
    }
}

fn save_screens(s: &mut Deck, tx: &mut Tx) {
    let ids: Vec<u64> = s.profiles.ids().collect();
    let chosen = chosen(s, &groups(s));
    let screens = chosen.into_iter().map(|(i, page)| (ids[i], page));
    pack::save(s, tx, What::Screens(screens.collect()))
}

pub fn page(s: &Deck, w: f32, h: f32, k: &Kit) -> El {
    let open = button(
        k,
        "backup-file",
        t!("media-choose-file"),
        ButtonVariant::Neutral,
    )
    .on_press(unpack::choose);
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(12.)
        .scroll(rune::ScrollSpec::default())
        .children(banner(s, k))
        .child(finder::findable(
            what(s, w, h, k),
            t!("backup-save"),
            t!("prefs-backup-words"),
        ))
        .child(controls::section(t!("backup-bring-back")).mt(8.))
        .child(group(
            w,
            vec![setting(t!("backup-open"), t!("backup-open-help"), open)],
        ))
        .children(release_ui::copies(s, w, k))
        .child(el().h(16.))
}

/// The card where people choose what to save.
fn what(s: &Deck, w: f32, h: f32, k: &Kit) -> El {
    let some = s.backup.some;
    let inner = w - 32.;
    let room = (h - 330.).clamp(190., 460.);
    let groups = groups(s);
    let several = groups.len() > 1;
    let choice = controls::segments(
        &[t!("backup-everything"), t!("backup-some")],
        Some(some as usize),
    )
    .width(Some(340_f32.min(inner)))
    .on_pick(|s: &mut Deck, i: usize, _: &mut Tx| s.backup.some = i == 1)
    .build(k)
    .clickable()
    .key("backup-what");
    let title = text(t!("backup-question"))
        .font(rune::TextStyle::new(16., 600.))
        .color(ui(0.98));
    let mut card = controls::card(col())
        .w(w)
        .px(16.)
        .py(14.)
        .gap(12.)
        .radius(14.)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .center_y()
                .justify_between()
                .gap(10.)
                .child(title)
                .child(choice),
        );
    let list = |inside: El| {
        col()
            .w_full()
            .max_h(room)
            .key("backup-list")
            .scroll(rune::ScrollSpec::default())
            .child(inside)
    };
    let (about, more, save) = if some {
        let chosen = chosen(s, &groups);
        let total: usize = groups.iter().map(Group::screens).sum();
        let count = chosen.len();
        card = card
            .child(choose::counter(
                k,
                "backup",
                (count, total),
                choose_all,
                |s: &mut Deck| s.backup.chosen.clear(),
            ))
            .child(list(choose::screens(
                "backup", &groups, inner, &chosen, toggle,
            )));
        let save = if count == 0 {
            waiting(k, "backup-save", t!("themes-choose-screen"))
        } else {
            let name = t!("backup-save-screens", count = count);
            sure(
                k,
                "backup-save",
                &name,
                ButtonVariant::Contrast,
                save_screens,
            )
        };
        let about = t!("backup-about-screens").to_owned();
        (about, t!("backup-left-out"), save)
    } else {
        card = card.child(list(if several {
            choose::cards(&groups, inner, None)
        } else {
            choose::large(&groups[0], inner)
        }));
        let about = if several {
            t!("backup-about-profiles", count = groups.len())
        } else {
            t!("backup-about-one").to_owned()
        };
        let save = sure(
            k,
            "backup-save",
            t!("backup-save"),
            ButtonVariant::Contrast,
            |s, tx| pack::save(s, tx, What::Everything),
        );
        (about, t!("backup-no-passwords"), save)
    };
    card.child(el().w_full().h(1.).fill(ui(0.38))).child(
        row()
            .w_full()
            .flex_wrap()
            .center_y()
            .gap(12.)
            .child(
                col()
                    .min_w(240_f32.min(inner))
                    .grow(1.)
                    .shrink()
                    .gap(2.)
                    .child(body(about).w_full().wrap())
                    .child(muted(more).w_full().wrap()),
            )
            .child(save),
    )
}

/// What happened last, over the page.
fn banner(s: &Deck, k: &Kit) -> Option<El> {
    let note = s.backup.note.as_ref()?;
    let another = |what: &What| {
        let what = what.clone();
        button(
            k,
            "backup-another-place",
            t!("backup-another-place"),
            ButtonVariant::Neutral,
        )
        .on_press(move |s: &mut Deck, tx: &mut Tx| pack::save(s, tx, what.clone()))
    };
    let undo = || {
        unpack::can_undo(s).then(|| {
            sure(
                k,
                "backup-undo",
                t!("common-undo"),
                ButtonVariant::Neutral,
                undo,
            )
        })
    };
    let (good, title, more, action): (bool, String, &str, Option<El>) = match note {
        Note::NotSaved(what) => (
            false,
            t!("backup-not-saved").into(),
            t!("backup-not-saved-help"),
            Some(another(what)),
        ),
        Note::Damaged(name) => (
            false,
            t!("backup-damaged-profile", name = name.as_str()),
            t!("backup-damaged-profile-help"),
            None,
        ),
        Note::NoList => (
            false,
            t!("backup-no-list").into(),
            t!("backup-no-list-help"),
            None,
        ),
        Note::CopyFailed => (
            false,
            t!("updates-restore-failed").into(),
            t!("backup-copy-failed-help"),
            undo(),
        ),
        Note::NotReplaced => (
            false,
            t!("backup-not-replaced").into(),
            t!("backup-not-replaced-help"),
            None,
        ),
        Note::Busy => (
            false,
            t!("backup-busy").into(),
            t!("backup-busy-help"),
            undo(),
        ),
        Note::NotAdded => (
            false,
            t!("backup-not-added").into(),
            t!("backup-not-added-help"),
            None,
        ),
        Note::NotUndone => (
            false,
            t!("backup-not-undone").into(),
            t!("backup-not-undone-help"),
            undo(),
        ),
        Note::Added(text) => (true, text.clone(), "", undo()),
        Note::Replaced => (true, t!("backup-replaced").into(), "", undo()),
        Note::Restored => (true, t!("updates-restored").into(), "", undo()),
    };
    let level = if good {
        notices::Level::Success
    } else {
        notices::Level::Error
    };
    let words = col()
        .min_w(0.)
        .grow(1.)
        .shrink()
        .gap(2.)
        .child(body(title).w_full().wrap())
        .children((!more.is_empty()).then(|| muted(more).color(ui(0.86)).w_full().wrap()));
    Some(
        row()
            .key("backup-note")
            .role("alert")
            .w_full()
            .px(14.)
            .py(12.)
            .gap(12.)
            .center_y()
            .radius(12.)
            .fill(level.color().alpha(0.12))
            .border(1., level.color().alpha(0.5))
            .child(level.icon())
            .child(words)
            .children(action),
    )
}

fn undo(s: &mut Deck, tx: &mut Tx) {
    s.backup.note = match unpack::undo(s) {
        Ok(None) => {
            s.status = notices::done(t!("backup-undone"));
            None
        }
        Ok(Some(copy)) => release_ui::bring_back(s, tx, copy),
        Err(_) => Some(Note::NotUndone),
    }
}

/// After a restart that changed the settings: says how it went, on this page.
pub fn after(s: &mut Deck, replaced: bool, copy: Option<String>) {
    s.panel = BACKUP;
    s.backup.note = Some(match (replaced, &copy) {
        (true, Some(_)) => Note::Replaced,
        (true, None) => Note::NotReplaced,
        (false, Some(_)) => Note::Restored,
        (false, None) => Note::CopyFailed,
    });
    if let Some(copy) = copy {
        unpack::remember(s, Undo::Copy(copy))
    }
}
