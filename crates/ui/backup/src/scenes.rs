//! Made-up moments of the page, for pictures and tests.
use super::*;
use backup::{Way, Wrong};
use profiles::Profile;

const SCREENS: [&str; 5] = ["Morning", "Music", "Kitchen", "Evening", "Weekend"];

/// A profile with this many screens.
fn dress(s: &mut Deck, screens: usize) {
    let looks = themes::all();
    let widgets = layout::sample_widgets(None);
    s.layouts = vec![widgets; screens];
    for item in s.layouts.iter_mut().flatten() {
        item.id = layout::fresh_id()
    }
    s.names = (0..screens).map(|i| i + 3).collect();
    s.sidebar = screens::Sidebar::new(SCREENS[..screens].iter().map(|n| (*n).into()).collect());
    for (i, name) in s.names.iter().enumerate() {
        s.looks
            .insert(*name, looks[(i * 5 + screens) % looks.len()]);
    }
    s.swipe = Swipe::new(screens)
}

fn copies(s: &mut Deck) {
    s.release.copies = [("0.2.0", 1_766_601_600), ("0.1.0", 1_764_666_900)]
        .map(|(version, time)| release::settings::Copy {
            name: version.into(),
            version: version.into(),
            time,
            nightly: false,
        })
        .into()
}

pub fn one(s: &mut Deck) {
    dress(s, 3);
    s.panel = BACKUP
}

pub fn several(s: &mut Deck) {
    dress(s, 5);
    s.panel = BACKUP;
    copies(s);
    s.profiles.book.profiles[0].name = "Everyday".into();
    for (i, (name, screens)) in [("Games", 4), ("Work", 5)].into_iter().enumerate() {
        let id = i as u64 + 1;
        s.profiles.book.profiles.push(Profile {
            id,
            name: name.into(),
            key: (0, 0),
        });
        let mut deck = Box::new(deck::glance(id));
        dress(&mut deck, screens);
        let deck = Some(deck);
        s.backup.known.push(Known { id, deck });
    }
    s.backup.seen = Some((s.profile, s.profiles.ids().collect()))
}

pub fn some(s: &mut Deck) {
    several(s);
    s.backup.some = true;
    s.backup.chosen = [(0, 0), (0, 1), (1, 0), (1, 1), (1, 2), (1, 3)].into()
}

pub fn none(s: &mut Deck) {
    several(s);
    s.backup.some = true
}

pub fn damaged(s: &mut Deck) {
    several(s);
    s.backup.known[1].deck = None;
    s.backup.note = Some(Note::Damaged("Work".into()))
}

pub fn not_saved(s: &mut Deck) {
    several(s);
    s.backup.note = Some(Note::NotSaved(What::Everything))
}

pub fn added(s: &mut Deck) {
    several(s);
    s.backup.note = Some(Note::Added(t!("backup-profiles-added", count = 2)));
    let book = s.profiles.book.clone();
    unpack::remember(s, Undo::Profiles(vec![], book))
}

/// A file with the same three profiles.
fn file(s: &mut Deck, way: Way) {
    several(s);
    let part = |name: &str, deck: &Deck| {
        let content = backup::parse(backup::archive(deck, None));
        content.map(|content| backup::Part {
            name: name.into(),
            key: (0, 0),
            used: false,
            content,
        })
    };
    let mut profiles: Vec<_> = part("Everyday", s).into_iter().collect();
    for (known, name) in s.backup.known.iter().zip(["Games", "Work"]) {
        profiles.extend(known.deck.as_ref().and_then(|d| part(name, d)))
    }
    let file = backup::File {
        version: "0.2.0".into(),
        saved: 1_766_601_600,
        everything: true,
        old: false,
        profiles,
        rules: vec![],
        order: Default::default(),
        delay: 0,
        auto_key: (0, 0),
        manual: None,
        shortcuts: Default::default(),
        scenes: Default::default(),
        strip: Default::default(),
    };
    let mut o = unpack::opened("margo-backup.json".into(), Ok(file));
    o.way = way;
    s.backup.open = Some(o)
}

pub fn open(s: &mut Deck) {
    file(s, Way::Profiles);
    if let Some(o) = &mut s.backup.open {
        o.parts.remove(&0);
        o.lost.insert((1, 0), [3, 0, 0]);
    }
}

pub fn open_screens(s: &mut Deck) {
    file(s, Way::Screens);
    if let Some(o) = &mut s.backup.open {
        o.screens.retain(|c| c.0 == 1 || *c == (0, 1))
    }
}

pub fn replace(s: &mut Deck) {
    file(s, Way::Replace)
}

pub fn older(s: &mut Deck) {
    file(s, Way::Replace);
    if let Some(o) = &mut s.backup.open {
        if let Ok(file) = &mut o.file {
            file.old = true;
            file.profiles.truncate(1)
        }
        o.decks.truncate(1);
        o.parts = [0].into();
        o.screens.retain(|c| c.0 == 0)
    }
}

fn wrong(s: &mut Deck, name: &str, wrong: Wrong) {
    several(s);
    s.backup.open = Some(unpack::opened(name.into(), Err(wrong)))
}

pub fn bad(s: &mut Deck) {
    wrong(s, "holiday-list.json", Wrong::NotMargo)
}

pub fn newer(s: &mut Deck) {
    wrong(s, "margo-backup.json", Wrong::Newer("0.4.0".into()))
}
