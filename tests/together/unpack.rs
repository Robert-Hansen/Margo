use crate::*;
use backup::{File, Note, Undo, What, Wrong};
use pack::pack;
use profiles::{Action, Book, Condition, ROOT, Rule, Trigger, file, finish, initialize, switch};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use unpack::*;

/// Settings of their own, gone after the test.
struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn rule(pattern: &str, target: usize) -> Rule {
    let first = Condition {
        trigger: Trigger::Running,
        mode: Default::default(),
        pattern: pattern.into(),
    };
    Rule {
        first,
        more: vec![],
        any: false,
        target,
        off: false,
    }
}

fn note(s: &mut Deck, page: usize, text: &str) -> u64 {
    let mut item = layout::placed(kinds::DRIVES, 0, 0, 10, 6);
    item.id = layout::fresh_id();
    s.layouts[page] = vec![item];
    s.work.set(item.id, text.into(), 1);
    item.id
}

/// Everyday, Work and Gaming, with Everyday in use.
fn three() -> (Place, Deck) {
    let folder = std::env::temp_dir().join(format!("margo-pack-{}", layout::fresh_id()));
    fs::create_dir(&folder).unwrap();
    ROOT.with(|r| r.set(folder.clone()).unwrap());
    let mut s = init();
    s.sidebar.titles[0] = "Morning".into();
    note(&mut s, 0, "milk");
    save(&mut s);
    initialize(&mut s);
    for (i, name) in ["Work", "Gaming"].into_iter().enumerate() {
        profiles::begin(&mut s, Action::Copy);
        s.profiles.draft = rune::TextEdit::new(name);
        finish(&mut s);
        s.theme = i + 1;
        s.sidebar.titles[0] = format!("First of {name}");
        save(&mut s);
        assert!(s.status.is_empty(), "{}", s.status.text);
    }
    let mut book = s.profiles.book.clone();
    book.profiles[0].name = "Everyday".into();
    book.profiles[1].key = (3, 65);
    book.profiles[2].key = (3, 66);
    book.rules = vec![rule("code.exe", 1), rule("game.exe", 2)];
    book.manual = None;
    book.delay = 3;
    assert!(profiles::commit(&mut s, book));
    switch(&mut s, 0, false);
    assert_eq!(s.profile, 0);
    (Place(folder), s)
}

fn all(s: &Deck, what: &What) -> File {
    let text = pack(s, what).unwrap().to_string();
    backup::read(text.as_bytes()).ok().unwrap()
}

/// Every file below a folder.
fn tree(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(tree(&path))
        } else if !path.ends_with("activity.jsonl") {
            found.insert(path.clone(), fs::read(path).unwrap());
        }
    }
    found
}

fn set(items: &[usize]) -> BTreeSet<usize> {
    items.iter().copied().collect()
}

fn note_of(s: &Deck, page: usize) -> String {
    s.work.config(s.layouts[page][0].id).unwrap().0
}

#[test]
fn three_profiles_go_there_and_back() {
    let (_place, mut s) = three();
    s.scenes.scenes[0].on = true;
    s.strip.minutes = 25;
    s.setup.keys = [(3, 49), (3, 50), (0, 0)];
    let file = all(&s, &What::Everything);
    let names: Vec<_> = file.profiles.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Everyday", "Work", "Gaming"]);
    let used: Vec<_> = file.profiles.iter().map(|p| p.used).collect();
    assert_eq!(used, [true, false, false]);
    assert_eq!(file.profiles[2].key, (3, 66));
    assert_eq!(file.profiles[2].content.theme, 2);
    assert_eq!(file.profiles[1].content.titles[0], "First of Work");
    assert_eq!(file.profiles[0].content.layouts, s.layouts);
    assert_eq!((file.rules.len(), file.delay, file.manual), (2, 3, None));
    assert_eq!(file.scenes[0]["on"], true);
    assert_eq!(file.strip["minutes"], 25);
    assert_eq!(file.shortcuts, s.setup.data());
}

#[test]
fn the_newest_state_is_saved() {
    let (_place, mut s) = three();
    s.sidebar.titles[0] = "Not written yet".into();
    let file = all(&s, &What::Everything);
    assert_eq!(file.profiles[0].content.titles[0], "Not written yet");
}

#[test]
fn nothing_private_is_inside() {
    let (place, mut s) = three();
    let picture = place.0.join("holiday.png");
    fs::write(&picture, "x").unwrap();
    fs::write(place.0.join("links.json"), "obs-address token-1234").unwrap();
    fs::create_dir(place.0.join("music-login")).unwrap();
    fs::write(place.0.join("music-login/session"), "music-session").unwrap();
    let mut shown = layout::placed(kinds::SLIDESHOW, 0, 0, 10, 6);
    shown.id = layout::fresh_id();
    let mut dates = layout::placed(calendar::KIND, 10, 0, 10, 6);
    dates.id = layout::fresh_id();
    s.layouts[0].extend([shown, dates]);
    s.tools.assign(shown.id, 22, vec![picture]);
    s.work
        .set(dates.id, "https://example.com/secret.ics".into(), 0);
    let some = pack(&s, &What::Screens(vec![(0, 0)])).unwrap().to_string();
    for private in [
        "holiday",
        "secret.ics",
        "obs-address",
        "token-1234",
        "session",
    ] {
        assert!(!some.contains(private), "{private}");
    }
    let everything = pack(&s, &What::Everything).unwrap().to_string();
    assert!(everything.contains("holiday"));
    for private in ["obs-address", "token-1234", "music-session"] {
        assert!(!everything.contains(private), "{private}");
    }
}

#[test]
fn chosen_screens_stay_with_their_profile() {
    let (_place, s) = three();
    let work = s.profiles.book.profiles[1].id;
    let file = all(&s, &What::Screens(vec![(0, 1), (work, 0), (work, 2)]));
    assert!(!file.everything && !file.whole());
    let sizes: Vec<_> = file
        .profiles
        .iter()
        .map(|p| (p.name.as_str(), p.key, p.content.layouts.len()))
        .collect();
    assert_eq!(sizes, [("Everyday", (0, 0), 1), ("Work", (0, 0), 2)]);
}

#[test]
fn an_unreadable_profile_stops_it() {
    let (_place, s) = three();
    let path = file(s.profiles.book.profiles[1].id, "layout.bin");
    fs::write(&path, "broken").unwrap();
    assert_eq!(
        pack(&s, &What::Everything),
        Err(Note::Damaged("Work".into()))
    );
    assert_eq!(fs::read(path).unwrap(), b"broken");
}

#[test]
fn files_are_named_after_what_is_inside() {
    let (_place, mut s) = three();
    s.sidebar.titles[0] = "CPU / GPU?".into();
    let name = |what| pack::file_name(&s, &what);
    assert_eq!(name(What::Everything), "margo-backup.json");
    assert_eq!(name(What::Profile), "Everyday.json");
    assert_eq!(name(What::Screens(vec![(0, 0)])), "CPU - GPU-.json");
    assert_eq!(
        name(What::Screens(vec![(0, 0), (0, 1)])),
        "margo-screens.json"
    );
}

#[test]
fn a_failed_save_leaves_the_older_file() {
    let (place, mut s) = three();
    let path = place.0.join("backup.json");
    fs::write(&path, "older").unwrap();
    // Something in the way of the file beside it.
    fs::create_dir(place.0.join("backup.json.tmp")).unwrap();
    pack::saved(&mut s, &path, b"new", What::Everything);
    assert_eq!(s.backup.note, Some(Note::NotSaved(What::Everything)));
    assert_eq!(s.panel, BACKUP);
    assert_eq!(fs::read(&path).unwrap(), b"older");
}

#[test]
fn names_and_shortcuts_make_room() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    add_profiles(&mut s, &file, &set(&[1])).unwrap();
    add_profiles(&mut s, &file, &set(&[1])).unwrap();
    let book = &s.profiles.book;
    let names: Vec<_> = book.profiles.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Everyday", "Work", "Gaming", "Work 2", "Work 3"]);
    assert_eq!(book.profiles[3].key, (0, 0));
    assert_eq!(s.profile, 0, "the profile in use stays");
    let long = "x".repeat(screens::MAX_NAME);
    let mut book = Book::default();
    book.profiles[0].name = long.clone();
    let free = free_name(&book, &long);
    assert!(free.ends_with(" 2") && screens::valid(&free));
}

#[test]
fn rules_come_below_and_keep_their_target() {
    let (_place, mut s) = three();
    let mut file = all(&s, &What::Everything);
    file.rules = vec![rule("a", 0), rule("b", 2), rule("c", 1)];
    add_profiles(&mut s, &file, &set(&[1, 2])).unwrap();
    let rules = s.profiles.book.rules.iter();
    let rules: Vec<_> = rules
        .map(|r| (r.first.pattern.as_str(), r.target))
        .collect();
    assert_eq!(
        rules,
        [("code.exe", 1), ("game.exe", 2), ("b", 4), ("c", 3)]
    );
    let deck = deck::glance(s.profiles.book.profiles[4].id);
    assert_eq!(deck.sidebar.titles[0], "First of Gaming");
    assert_eq!((deck.theme, note_of(&deck, 0).as_str()), (2, "milk"));
}

#[test]
fn adding_twice_shares_nothing() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    let first = BTreeSet::from([(0, 0)]);
    add_screens(&mut s, &file, &first).unwrap();
    add_screens(&mut s, &file, &first).unwrap();
    s.work.set(s.layouts[3][0].id, "bread".into(), 1);
    assert_eq!(note_of(&s, 0), "milk");
    assert_eq!(note_of(&s, 3), "bread");
    assert_eq!(note_of(&s, 4), "milk");
}

#[test]
fn screens_go_behind_those_in_use() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    s.panel = BACKUP;
    let kept = s.layouts.clone();
    add_screens(&mut s, &file, &BTreeSet::from([(0, 1), (2, 0)])).unwrap();
    assert_eq!(s.layouts.len(), 5);
    assert_eq!(s.layouts[..3], kept[..]);
    assert_eq!(display_name(&s, 3), display_name(&s, 1));
    assert_eq!(display_name(&s, 4), "First of Gaming");
    assert_eq!((s.page, s.panel), (0, BACKUP));
    let s = init();
    assert_eq!(s.layouts.len(), 5, "they are written");
}

#[test]
fn missing_pictures_are_counted() {
    let (place, mut s) = three();
    let here = place.0.join("here.png");
    fs::write(&here, "x").unwrap();
    let mut item = layout::placed(kinds::SLIDESHOW, 20, 0, 10, 6);
    item.id = layout::fresh_id();
    s.layouts[0].push(item);
    let gone = |i| place.0.join(format!("gone{i}.png"));
    s.tools
        .assign(item.id, 22, vec![gone(1), here.clone(), gone(2), gone(3)]);
    let file = all(&s, &What::Everything);
    let o = opened("a.json".into(), Ok(file));
    assert_eq!(o.lost[&(0, 0)], [3, 0, 0]);
    let file = o.file.ok().unwrap();
    add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).unwrap();
    let new = s.layouts[3]
        .iter()
        .find(|r| r.kind == kinds::SLIDESHOW)
        .unwrap()
        .id;
    assert_eq!(s.tools.paths(new), [here]);
}

#[test]
fn buttons_to_set_up_again_are_counted() {
    let (_place, mut s) = three();
    layout::folder_scene(&mut s);
    let id = s.layouts[0][0].id;
    let mut f = folder::Folder::default();
    f.items = vec![
        folder::Item::new(folder::Action::Application(Some("editor.exe".into()))),
        folder::Item::new(folder::Action::Play),
    ];
    s.work.set(id, serde_json::to_string(&f).unwrap(), 0);
    let o = opened("a.json".into(), Ok(all(&s, &What::Everything)));
    assert_eq!(o.lost[&(0, 0)], [0, 1, 0]);
}

#[test]
fn undo_gives_back_exactly_what_was_there() {
    let (place, mut s) = three();
    let file = all(&s, &What::Everything);
    save(&mut s);
    let before = tree(&place.0);
    add_profiles(&mut s, &file, &set(&[0, 2])).unwrap();
    assert_ne!(tree(&place.0), before);
    assert!(can_undo(&s));
    undo(&mut s).unwrap();
    assert_eq!(tree(&place.0), before);
    assert!(!can_undo(&s));
    let layouts = s.layouts.clone();
    add_screens(&mut s, &file, &BTreeSet::from([(0, 0), (1, 1)])).unwrap();
    assert_ne!(tree(&place.0), before);
    undo(&mut s).unwrap();
    assert_eq!(tree(&place.0), before);
    assert_eq!(s.layouts, layouts);
}

#[test]
fn undo_ends_with_the_next_change() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    let changes: [fn(&mut Deck); 5] = [
        |s| s.layouts[0][0].x += 1,
        |s| s.sidebar.titles[1] = "Other".into(),
        |s| s.work.set(s.layouts[0][0].id, "eggs".into(), 1),
        |s| s.profiles.book.rules.clear(),
        |s| {
            switch(s, 1, false);
            switch(s, 0, false)
        },
    ];
    for (i, change) in changes.into_iter().enumerate() {
        add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).unwrap();
        assert!(can_undo(&s));
        change(&mut s);
        assert!(!can_undo(&s), "{i}");
        let n = s.layouts.len();
        undo(&mut s).unwrap();
        assert_eq!(s.layouts.len(), n);
    }
}

#[test]
fn half_an_import_is_taken_back() {
    let (place, mut s) = three();
    let mut file = all(&s, &What::Everything);
    // No screens at all cannot be saved as a profile.
    file.profiles[2].content.layouts.clear();
    file.profiles[2].content.names.clear();
    file.profiles[2].content.titles.clear();
    let before = tree(&place.0);
    assert!(add_profiles(&mut s, &file, &set(&[1, 2])).is_err());
    assert_eq!(tree(&place.0), before);
    assert_eq!(s.profiles.book.profiles.len(), 3);
    let folders = fs::read_dir(place.0.join("profiles")).unwrap().count();
    assert_eq!(folders, 2);
}

#[test]
fn a_viewer_and_a_bad_file_change_nothing() {
    let (place, mut s) = three();
    let file = all(&s, &What::Everything);
    let path = place.0.join("bad.json");
    fs::write(&path, "{}").unwrap();
    let before = tree(&place.0);
    open(&mut s, &path);
    let o = s.backup.open.take().unwrap();
    assert_eq!(o.name, "bad.json");
    assert_eq!(o.file.err(), Some(Wrong::NotMargo));
    s.access.viewer = true;
    assert!(add_profiles(&mut s, &file, &set(&[0])).is_err());
    assert!(add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).is_err());
    assert!(prepare(&mut s, &file, &place.0).is_err());
    assert_eq!(tree(&place.0), before);
}

#[test]
fn replacing_keeps_what_belongs_to_the_computer() {
    let (place, mut s) = three();
    let file = all(&s, &What::Everything);
    for name in ["links.json", "language.txt", "controller-window.json"] {
        fs::write(place.0.join(name), name).unwrap()
    }
    fs::write(place.0.join("overlay.json"), r#"{"enabled":true}"#).unwrap();
    // Later there is another list, and other screens.
    s.sidebar.titles[0] = "Newer".into();
    let mut book = s.profiles.book.clone();
    book.rules.clear();
    book.profiles.truncate(2);
    assert!(profiles::commit(&mut s, book));
    save(&mut s);
    let before = tree(&place.0);
    prepare(&mut s, &file, &place.0).unwrap();
    let next = place.0.join(PREPARED);
    let same = tree(&place.0);
    let same = same.into_iter().filter(|(p, _)| !p.starts_with(&next));
    assert_eq!(same.collect::<BTreeMap<_, _>>(), before);
    for name in ["links.json", "language.txt", "controller-window.json"] {
        assert_eq!(fs::read_to_string(next.join(name)).unwrap(), name)
    }
    profiles::within(&next, || {
        let mut s = init();
        initialize(&mut s);
        assert_eq!(s.sidebar.titles[0], "Morning");
        assert_eq!(note_of(&s, 0), "milk");
        let book = &s.profiles.book;
        assert_eq!((book.profiles.len(), book.rules.len()), (3, 2));
        assert_eq!(book.profiles[1].name, "Work");
        switch(&mut s, 2, false);
        assert_eq!(s.sidebar.titles[0], "First of Gaming");
        let overlay: Value = profiles::json(0, output::FILE).unwrap();
        assert_eq!(overlay["enabled"], false);
    });
}

#[test]
fn an_older_file_replaces_one_profile() {
    let (place, mut s) = three();
    let mut old = backup::archive(&s, None);
    old["titles"][0] = json!("From long ago");
    let old = backup::read(old.to_string().as_bytes()).ok().unwrap();
    switch(&mut s, 1, false);
    prepare(&mut s, &old, &place.0).unwrap();
    let next = place.0.join(PREPARED);
    let (work, gaming) = (s.profile, s.profiles.book.profiles[2].id);
    let bytes = |folder: &Path, id| profiles::within(folder, || fs::read(file(id, "layout.bin")));
    for id in [0, gaming] {
        assert_eq!(bytes(&next, id).unwrap(), bytes(&place.0, id).unwrap())
    }
    let titles = profiles::within(&next, || deck::glance(work).sidebar.titles);
    assert_eq!(titles[0], "From long ago");
    assert_eq!(
        fs::read(next.join(profiles::BOOK)).unwrap(),
        fs::read(place.0.join(profiles::BOOK)).unwrap()
    );
}

#[test]
fn older_looks_have_defaults() {
    let mut s = init();
    s.chart_settings.speed = charts::motion::Speed::Off;
    s.chart_settings.markers = false;
    s.custom.rgb = Some([27, 94, 186]);
    s.options.cards = options::STUDIO;
    let mut data = backup::archive(&s, None);
    let read = |data: &Value| backup::parse(data.clone()).unwrap();
    assert_eq!(read(&data).chart_settings, s.chart_settings);
    assert_eq!(read(&data).custom, s.custom.rgb);
    assert_eq!(read(&data).options.cards, options::STUDIO);
    data["widget_font"] = json!("@missing-font");
    assert_eq!(read(&data).font, "");
    for name in ["widget_font", "chart_settings"] {
        data.as_object_mut().unwrap().remove(name);
    }
    assert_eq!(read(&data).font, "");
    assert_eq!(read(&data).chart_settings, Default::default());
}

#[test]
fn every_look_of_a_widget_comes_back() {
    let (_place, mut s) = three();
    let mut sensors = layout::placed(kinds::SENSORS, 0, 0, 18, 12);
    sensors.mode = 7;
    let mut other = layout::placed(kinds::MIXER, 33, 6, 15, 6);
    other.mode = 2;
    other.style = 2;
    s.layouts[0] = vec![sensors, other];
    save(&mut s);
    let file = all(&s, &What::Everything);
    let back = &file.profiles[0].content.layouts[0];
    assert_eq!(back[0].mode, 7);
    assert_eq!(back[1].style, 2);
}

#[test]
fn a_feed_has_its_first_source_at_once() {
    let (_place, mut s) = three();
    s.layouts[0].push(layout::placed(kinds::RSS, 20, 0, 12, 6));
    let screen = What::Screens(vec![(0, 0)]);
    let file = all(&s, &screen);
    add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).unwrap();
    let new = s
        .layouts
        .last()
        .unwrap()
        .iter()
        .find(|r| r.kind == kinds::RSS);
    assert_eq!(s.work.config(new.unwrap().id).unwrap().0, work::spec(51).2);
}

#[test]
fn screens_are_turned_with_the_display() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    layout::turn_all(&mut s, true);
    add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).unwrap();
    assert!(s.layouts.iter().flatten().all(|r| r.tall));
    layout::follow(&mut s);
    assert!(can_undo(&s));
}

#[test]
fn undo_goes_along_when_profiles_switch() {
    let (place, mut s) = three();
    let file = all(&s, &What::Everything);
    let before = tree(&place.0);
    add_profiles(&mut s, &file, &set(&[1])).unwrap();
    // A rule may choose the new one at once.
    switch(&mut s, 3, false);
    assert!(s.profile != 0 && can_undo(&s));
    undo(&mut s).unwrap();
    assert_eq!((s.profile, s.profiles.book.profiles.len()), (0, 3));
    assert_eq!(tree(&place.0), before);
    remember(&mut s, Undo::Copy("0.2.0".into()));
    switch(&mut s, 1, false);
    assert!(can_undo(&s));
}

#[test]
fn undo_ends_when_a_counter_counts() {
    let (_place, mut s) = three();
    let file = all(&s, &What::Everything);
    add_screens(&mut s, &file, &BTreeSet::from([(0, 0)])).unwrap();
    let id = s.layouts.last().unwrap()[0].id;
    s.sessions.0.lock().unwrap().entry(id).or_default().number = 4;
    assert!(!can_undo(&s));
}

#[test]
fn a_failed_undo_can_be_tried_again() {
    let (place, mut s) = three();
    let file = all(&s, &What::Everything);
    add_profiles(&mut s, &file, &set(&[1])).unwrap();
    // A folder in its place, so that the list cannot be written.
    let book = place.0.join(profiles::BOOK);
    fs::remove_file(&book).unwrap();
    fs::create_dir(&book).unwrap();
    assert!(undo(&mut s).is_err());
    fs::remove_dir(&book).unwrap();
    assert!(can_undo(&s));
    undo(&mut s).unwrap();
    assert_eq!(s.profiles.book.profiles.len(), 3);
}

#[test]
fn what_a_shared_file_leaves_out_is_counted() {
    let (_place, mut s) = three();
    let list = layout::placed(kinds::CHECKLIST, 20, 0, 12, 6);
    s.work.set(list.id, "buy milk".into(), 1);
    s.layouts[0].push(list);
    let file = all(&s, &What::Screens(vec![(0, 0)]));
    let o = opened("a.json".into(), Ok(file));
    assert_eq!(o.lost[&(0, 0)].iter().sum::<usize>(), 1);
    let o = opened("a.json".into(), Ok(all(&s, &What::Everything)));
    assert_eq!(o.lost[&(0, 0)].iter().sum::<usize>(), 0);
}
