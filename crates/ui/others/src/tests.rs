use super::*;
use std::{fs, path::Path};

fn names() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../screens");
    let files = fs::read_dir(folder).unwrap().map(|f| f.unwrap().path());
    let json = files.filter(|f| f.extension().is_some_and(|e| e == "json"));
    let names = json.map(|f| f.file_stem().unwrap().to_string_lossy().into_owned());
    names.filter(|n| n != "list").collect()
}

/// Whoever adds a screen learns here what is wrong with it.
#[test]
fn every_screen_of_the_project_can_be_shown() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../screens");
    let json = fs::read_to_string(folder.join("list.json")).unwrap();
    let lines: Vec<Value> = serde_json::from_str(&json).unwrap();
    let entries = list(&json).unwrap();
    assert_eq!(entries.len(), lines.len(), "a line of the list is wrong");
    let listed: BTreeSet<_> = entries.iter().map(|e| e.file.clone()).collect();
    assert_eq!(listed, names(), "the list and the files differ");
    for name in listed {
        let bytes = fs::read(folder.join(format!("{name}.json"))).unwrap();
        assert!(bytes.len() < 1 << 20, "{name} is too large");
        let json = String::from_utf8(bytes).unwrap();
        let Content::Here(opened) = read(Some(&json)) else {
            panic!("{name} is not one screen that was saved to share")
        };
        // What the page would throw away must not be public either.
        let file = opened.file.as_ref().ok().unwrap();
        let raw = backup::read(json.as_bytes()).ok().unwrap();
        let [kept, all] = [&file, &&raw].map(|f| f.profiles[0].content.configs.clone());
        assert_eq!(kept, all, "{name} has settings that do not belong there");
        assert!(raw.profiles[0].content.background.is_none(), "{name}");
    }
}

#[test]
fn a_file_changed_by_hand_brings_no_address() {
    let mut s = init();
    let stock = layout::placed(kinds::STOCK, 0, 0, 10, 6);
    s.layouts = vec![vec![layout::Widget { id: 7, ..stock }]];
    s.names = vec![0];
    let what = backup::What::Screens(vec![(s.profile, 0)]);
    let mut file = pack::pack(&s, &what).ok().unwrap();
    let content = &mut file["profiles"][0]["content"];
    content["configs"]["7"] = serde_json::json!(["https://example.com/look", 1]);
    content["background"] = "//example.com/a.png".into();
    let Content::Here(opened) = read(Some(&file.to_string())) else {
        panic!("it is still a screen")
    };
    let content = &opened.file.as_ref().ok().unwrap().profiles[0].content;
    assert!(!content.configs.to_string().contains("example.com"));
    assert!(content.background.is_none());
    // Everything of a profile is no screen to look at.
    let all = pack::pack(&s, &backup::What::Everything).ok().unwrap();
    assert!(matches!(read(Some(&all.to_string())), Content::Missing));
    assert!(matches!(read(None), Content::Missing));
}

/// A screen with these widgets, as somebody could write it by hand.
fn by_hand(list: &[(usize, u64)], id: u64, config: &str) -> Content {
    let mut s = init();
    let place = |(i, &(kind, id)): (usize, &(usize, u64))| layout::Widget {
        id,
        ..layout::placed(kind, i as i32 * 12, 0, 10, 6)
    };
    s.layouts = vec![list.iter().enumerate().map(place).collect()];
    s.names = vec![0];
    let what = backup::What::Screens(vec![(s.profile, 0)]);
    let mut file = pack::pack(&s, &what).ok().unwrap();
    file["profiles"][0]["content"]["configs"][id.to_string()] = serde_json::json!([config, 0]);
    read(Some(&file.to_string()))
}

#[test]
fn a_button_brings_no_app_to_look_at() {
    let mut button = folder::Folder::default();
    let app = folder::Action::Application(Some(r"\\example.com\share\a.exe".into()));
    button.items = vec![folder::Item::new(app)];
    let raw = serde_json::to_string(&button).unwrap();
    let Content::Here(opened) = by_hand(&[(kinds::MACRO, 7)], 7, &raw) else {
        panic!("it is still a screen")
    };
    let (drawn, _) = opened.decks[0].work.config(7).unwrap();
    assert!(!drawn.contains("example.com") && drawn.contains("Application"));
    assert_eq!(opened.lost[&(0, 0)][1], 1);
}

#[test]
fn widgets_do_not_share_a_number() {
    let link = "https://example.com/feed";
    let two = [(kinds::SENSORS, 7), (kinds::RSS, 7)];
    assert!(matches!(by_hand(&two, 7, link), Content::Missing));
    let two = [(kinds::SENSORS, 7), (kinds::RSS, 8)];
    let Content::Here(opened) = by_hand(&two, 8, link) else {
        panic!("it is still a screen")
    };
    assert!(opened.decks[0].work.config(8).is_none());
}

#[test]
fn a_screen_is_tried_and_given_back() {
    let mut s = init();
    let before = (s.layouts.clone(), s.page);
    scenes::trying(&mut s);
    assert!(!s.others.failed);
    assert_eq!(s.layouts.len(), before.0.len() + 1);
    assert_eq!((s.page, s.panel), (before.0.len(), GALLERY));
    assert!(unpack::undo(&mut s).is_ok());
    assert_eq!(
        (s.layouts.clone(), s.page, s.panel),
        (before.0, before.1, GALLERY)
    );
}

#[test]
fn a_kept_screen_does_not_change_the_display() {
    let mut s = init();
    scenes::one(&mut s);
    let (page, count) = (s.page, s.layouts.len());
    take(&mut s, "stream-night", false);
    assert_eq!((s.page, s.layouts.len()), (page, count + 1));
    // It stays when the page closes.
    s.panel = 2;
    assert!(settle(&mut s));
    assert!(s.others.taken.is_none() && s.layouts.len() == count + 1);
}

#[test]
fn it_says_what_is_missing() {
    let mut s = init();
    scenes::one(&mut s);
    let offer = s
        .others
        .offers
        .iter()
        .find(|o| o.entry.file == "stream-night");
    let Content::Here(opened) = &offer.unwrap().content else {
        panic!("it is here")
    };
    let all = needed(&s, &opened.decks[0]);
    let ready = |service| all.iter().find(|n| n.service == service).map(|n| n.ready);
    assert_eq!(ready(Service::Twitch), Some(true));
    assert_eq!(ready(Service::Obs), Some(false));
    assert_eq!(ready(Service::Unifi), None);
}

#[test]
fn a_picture_stays_until_the_new_one_is_here() {
    let entry = |file: &str| -> Entry {
        let text = serde_json::json!({"en-US": "A"});
        let line =
            serde_json::json!({"file": file, "group": "gaming", "name": text, "about": text});
        serde_json::from_value(line).unwrap()
    };
    let mut s = init();
    show(&mut s, vec![entry("a"), entry("b")]);
    s.others.offers[1].content = read(None);
    show(&mut s, vec![entry("b"), entry("c")]);
    let waits = |i: usize| matches!(s.others.offers[i].content, Content::Waiting);
    assert!(!waits(0) && waits(1));
}

#[test]
fn nothing_is_asked_before_the_page_opens() {
    let mut s = init();
    settle(&mut s);
    assert_eq!(s.others.state.step, Step::New);
    s.panel = GALLERY;
    assert!(settle(&mut s));
    assert_eq!(s.others.state.step, Step::Asking);
}
