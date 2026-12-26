use crate::*;
use margo_app::folder::start;
use margo_app::folder::*;
use std::path::PathBuf;

#[test]
fn wide_folder_record_and_grid() {
    let mut s = init();
    layout::wide_folder_scene(&mut s);
    let id = s.layouts[0][0].id;
    assert_eq!(capacity(&s, id), 12);
    s.folder.record = Some((id, None));
    let mut ev = rune::KeyEvent {
        key: rune::Key::Command('k'),
        mods: Default::default(),
    };
    ev.mods.cmd = true;
    ev.mods.shift = true;
    assert!(capture(&mut s, &ev));
    assert_eq!(
        Folder::read(&s, id).items[8].action,
        Action::Shortcut(Some((6, 75)))
    );
    for _ in 0..5 {
        add(&mut s, id, Item::new(Action::Files))
    }
    assert_eq!(Folder::read(&s, id).items.len(), 12);
    s.folder.open = Some(id);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("shortcut-0").unwrap();
    assert_eq!(rt.find("shortcut-3").unwrap().1, y);
    assert_eq!(rt.find("shortcut-4").unwrap().0, x);
    assert!(rt.find("shortcut-11").unwrap().1 > y);
}

#[test]
fn folder_editor_and_portable_backup() {
    let mut s = init();
    layout::folder_scene(&mut s);
    let id = s.layouts[0][0].id;
    s.work_input = rune::TextEdit::new("Studio");
    rename(&mut s, id);
    add(
        &mut s,
        id,
        Item {
            name: "Editor".into(),
            action: Action::Application(Some(PathBuf::from("private-path.exe"))),
        },
    );
    for _ in 0..6 {
        add(&mut s, id, Item::new(Action::PreviousScreen))
    }
    let what = backup::What::Screens(vec![(s.profile, 0)]);
    let archived = pack::pack(&s, &what).ok().unwrap();
    assert!(!archived.to_string().contains("private-path"));
    let file = backup::read(archived.to_string().as_bytes()).ok().unwrap();
    unpack::add_screens(&mut s, &file, &[(0, 0)].into()).unwrap();
    let new_id = s.layouts.last().unwrap()[0].id;
    assert_ne!(id, new_id);
    let f = Folder::read(&s, new_id);
    assert_eq!(f.items.len(), 9);
    assert_eq!(f.name, "Studio");
    assert_eq!(f.items[4].action, Action::Application(None));
    let added = s.layouts.len() - 1;
    s.panel = added + 2;
    select_page(&mut s, added);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    for key in ["folder-item-1", "move-left", "folder-remove"] {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..12 {
            rt.frame(0.016);
        }
    }
    let edited = Folder::read(&rt.state, new_id);
    assert_eq!(edited.items.len(), 8);
    assert_eq!(edited.items[0].action, Action::Files);
    assert_eq!(Folder::read(&rt.state, id).items.len(), 9);
}

#[test]
fn a_macro_runs_its_steps_in_order() {
    let mut s = init();
    layout::macro_layout(&mut s);
    let id = s.layouts[0][0].id;
    assert!(Folder::read(&s, id).items.is_empty());
    for action in [
        Action::NextScreen,
        Action::DiscordMute,
        Action::Wait(1),
        Action::NextScreen,
    ] {
        add(&mut s, id, Item::new(action))
    }
    assert!(uses_discord(&s, &s.layouts[0][0]));
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, &format!("macro-{id}"));
    // It waits after the first two, and tells what did not work.
    assert_eq!(rt.state.page, 1);
    assert_eq!(rt.state.folder.steps.len(), 1);
    assert!(rt.state.folder.failed.is_some());
    tick(&mut rt.state);
    assert_eq!(rt.state.page, 1);
    rt.state.folder.resume = Some(Instant::now());
    tick(&mut rt.state);
    assert_eq!(rt.state.page, 2);
    // A second tap stops it.
    start(&mut rt.state, id);
    assert!(!rt.state.folder.steps.is_empty());
    start(&mut rt.state, id);
    assert!(rt.state.folder.steps.is_empty() && rt.state.folder.running.is_none());
}
