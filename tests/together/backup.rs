use crate::*;
use backup::{Note, Way, What, Wrong};
use margo_app::backup_ui::{scenes, settle};
use testing::{reach, tap};

fn window(scene: fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (1200., 900.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.1);
    rt
}

fn says(rt: &mut rune::Runtime<Deck>, text: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| !e.exiting && e.text.is_some_and(|t| t.contains(text)))
}

fn open(rt: &rune::Runtime<Deck>) -> &backup::Opened {
    rt.state.backup.open.as_ref().unwrap()
}

#[test]
fn one_profile_shows_screens() {
    let mut rt = window(scenes::one);
    assert!(rt.find("backup-screen-2").is_some());
    assert!(says(&mut rt, "Kitchen") && says(&mut rt, "Open now"));
    assert!(says(&mut rt, "Every screen, plus your settings"));
    assert!(!says(&mut rt, "profiles with their screens"));
    // Nothing to choose a profile by either.
    tap(&mut rt, "backup-what/segment1");
    rt.frame(0.3);
    assert!(rt.find("backup-tick-0-2").is_some() && rt.find("backup-group-0").is_none());
}

#[test]
fn three_profiles_show_cards() {
    let mut rt = window(scenes::several);
    for id in 0..3 {
        assert!(rt.find(&format!("backup-profile-{id}")).is_some(), "{id}");
    }
    assert!(says(&mut rt, "5 screens, in use now") && says(&mut rt, "+2"));
    assert!(says(&mut rt, "All 3 profiles with their screens"));
}

#[test]
fn the_button_says_what_it_does() {
    let mut rt = window(scenes::none);
    assert!(says(&mut rt, "Choose a screen"));
    tap(&mut rt, "backup-tick-0-0");
    assert!(says(&mut rt, "Save 1 screen"));
    tap(&mut rt, "backup-tick-0-1");
    assert!(says(&mut rt, "Save 2 screens"));
    assert!(says(&mut rt, "2 of 14 screens chosen"));
    tap(&mut rt, "backup-all");
    assert!(says(&mut rt, "Save 14 screens"));
    tap(&mut rt, "backup-none");
    assert!(says(&mut rt, "Choose a screen"));
}

#[test]
fn a_tick_at_a_profile_takes_all() {
    let mut rt = window(scenes::none);
    tap(&mut rt, "backup-tick-0-3");
    tap(&mut rt, "backup-group-0");
    let five: Vec<_> = (0..5).map(|page| (0, page)).collect();
    assert!(rt.state.backup.chosen.iter().copied().eq(five));
    tap(&mut rt, "backup-group-0");
    assert!(rt.state.backup.chosen.is_empty());
}

#[test]
fn failing_to_save_offers_another_place() {
    let mut rt = window(scenes::several);
    let missing = std::path::Path::new("no-such-folder/deeper/margo.json");
    rt.update(|s, _| pack::saved(s, missing, b"{}", What::Everything));
    rt.frame(0.1);
    assert!(matches!(
        rt.state.backup.note,
        Some(Note::NotSaved(What::Everything))
    ));
    assert!(says(&mut rt, "The backup was not saved"));
    assert!(rt.find("backup-another-place").is_some());
}

#[test]
fn an_unreadable_profile_is_named() {
    let mut rt = window(scenes::damaged);
    assert!(says(&mut rt, "Work cannot be read"));
    assert!(says(&mut rt, "Cannot be read"));
    // Its screens cannot be chosen, and the others can.
    tap(&mut rt, "backup-what/segment1");
    rt.frame(0.3);
    tap(&mut rt, "backup-all");
    assert!(says(&mut rt, "Save 9 screens"));
}

#[test]
fn a_viewer_changes_nothing() {
    let mut s = init();
    scenes::open(&mut s);
    s.access.viewer = true;
    settle(&mut s);
    assert!(s.backup.open.is_none() && s.backup.known.is_empty());
    backup_ui::after(&mut s, true, Some("0.2.0".into()));
    assert!(!unpack::can_undo(&s));
}

#[test]
fn copies_are_on_the_page() {
    let mut rt = window(scenes::several);
    assert!(says(&mut rt, "Margo 0.2.0"));
    assert!(rt.find("no-copies").is_none());
    let rt = window(scenes::one);
    assert!(rt.find("no-copies").is_some());
}

#[test]
fn a_file_that_does_not_work_says_what_to_do() {
    for (wrong, says_so, key) in [
        (
            Wrong::NotMargo,
            "is not a Margo backup",
            "backup-another-file",
        ),
        (
            Wrong::Damaged,
            "a part of it is damaged",
            "backup-another-file",
        ),
        (Wrong::TooLarge, "is too large", "backup-another-file"),
        (
            Wrong::Unreadable,
            "could not be opened",
            "backup-another-file",
        ),
        (
            Wrong::Newer("9.0.0".into()),
            "saved with Margo 9.0.0",
            "backup-updates",
        ),
        (
            Wrong::Newer(String::new()),
            "Update Margo",
            "backup-updates",
        ),
    ] {
        let mut rt = window(scenes::several);
        rt.update(|s, _| s.backup.open = Some(unpack::opened("list.json".into(), Err(wrong))));
        rt.frame(0.1);
        rt.frame(0.3);
        assert!(says(&mut rt, says_so), "{says_so}");
        assert!(says(&mut rt, "Nothing was changed."));
        assert!(rt.find(key).is_some(), "{says_so}");
        if key == "backup-updates" {
            tap(&mut rt, key);
            assert_eq!(rt.state.panel, UPDATES)
        } else {
            tap(&mut rt, "backup-cancel");
            assert!(rt.state.backup.open.is_none())
        }
    }
}

#[test]
fn a_file_asks_what_to_take() {
    let mut rt = window(scenes::open);
    rt.frame(0.3);
    assert!(says(&mut rt, "3 profiles, 14 screens."));
    assert!(says(&mut rt, "Add 2 profiles"));
    // Only what is chosen counts.
    assert!(says(
        &mut rt,
        "3 pictures and videos are not on this computer"
    ));
    tap(&mut rt, "backup-profile-in-1");
    assert!(!says(&mut rt, "are not on this computer"));
    tap(&mut rt, "backup-profile-in-2");
    assert!(says(&mut rt, "Choose a profile"));
    tap(&mut rt, "backup-way/segment1");
    assert_eq!(open(&rt).way, Way::Screens);
    rt.frame(0.3);
    tap(&mut rt, "file-none");
    reach(&mut rt, "file-tick-1-0");
    assert!(says(&mut rt, "Add 1 screen"));
    tap(&mut rt, "backup-way/segment2");
    assert!(says(&mut rt, "This replaces all 3 of your profiles"));
    assert!(says(&mut rt, "Margo first keeps a copy"));
}

#[test]
fn an_older_file_replaces_one_profile() {
    let mut rt = window(scenes::older);
    rt.frame(0.3);
    assert!(says(&mut rt, "5 screens from one profile."));
    assert!(says(&mut rt, "Replace Everyday"));
    assert!(says(&mut rt, "Your other profiles stay."));
}

#[test]
fn leaving_the_page_forgets_it() {
    let mut rt = window(scenes::open);
    tap(&mut rt, "backup-cancel");
    rt.state.backup.some = true;
    reach(&mut rt, "prefs-general");
    settle(&mut rt.state);
    assert!(!rt.state.backup.some && rt.state.backup.known.is_empty());
    assert!(!settle(&mut rt.state), "nothing left to do at rest");
}

#[test]
fn after_a_restart_the_page_says_how_it_went() {
    for (replaced, copy, text, undo) in [
        (true, Some("0.2.0"), "Your backup is in place", true),
        (true, None, "Nothing was replaced", false),
        (false, Some("0.2.0"), "Settings copy restored", true),
        (false, None, "This copy could not be restored", false),
    ] {
        let mut s = init();
        s.release.copies = vec![release::settings::Copy {
            name: "0.2.0".into(),
            version: "0.2.0".into(),
            time: 0,
            nightly: false,
        }];
        backup_ui::after(&mut s, replaced, copy.map(Into::into));
        let mut rt = rune::Runtime::new(s, view, (1200., 900.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt.frame(0.1);
        assert_eq!(rt.state.panel, BACKUP);
        assert!(says(&mut rt, text), "{text}");
        assert_eq!(rt.find("backup-undo").is_some(), undo, "{text}");
        settle(&mut rt.state);
        assert!(rt.state.backup.note.is_some(), "it stays until they leave");
        // A change means that there is no way back to exactly this.
        rt.update(|s, _| s.layouts[0].clear());
        rt.frame(0.1);
        assert!(rt.find("backup-undo").is_none());
    }
}

#[test]
fn a_small_window_shows_every_button() {
    for scene in [
        scenes::open,
        scenes::open_screens,
        scenes::replace,
        scenes::older,
    ] {
        let mut s = init();
        scene(&mut s);
        let mut rt = rune::Runtime::new(s, view, (1000., 660.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt.frame(0.3);
        for key in ["backup-cancel", "backup-add"] {
            let (rect, _) = rt.presented(key).unwrap();
            assert!(rect[1] >= 0. && rect[1] + rect[3] <= 660., "{key} {rect:?}");
        }
    }
}

#[test]
fn an_update_that_waits_comes_first() {
    let mut rt = window(scenes::replace);
    rt.state.release.step = release::Step::Waiting("9.0.0".parse().unwrap());
    rt.frame(0.3);
    tap(&mut rt, "backup-add");
    rt.frame(0.1);
    assert!(matches!(rt.state.backup.note, Some(Note::Busy)));
    assert!(says(&mut rt, "An update comes first"));
}
