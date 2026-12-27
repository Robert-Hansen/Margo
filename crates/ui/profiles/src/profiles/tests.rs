use super::*;

#[test]
fn match_priority_manual_and_restore() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.profiles;
    m.apps.names = vec!["GAME.exe".into()];
    m.apps.focused = "code.exe".into();
    assert_eq!(m.book.desired(&m.apps), 1);
    m.book.rules.swap(0, 1);
    assert_eq!(m.book.desired(&m.apps), 2);
    m.book.manual = Some(0);
    assert_eq!(m.book.desired(&m.apps), 0);
    m.book.manual = None;
    m.apps.focused.clear();
    assert_eq!(m.book.desired(&m.apps), 1);
    m.apps.names.clear();
    assert_eq!(m.book.desired(&m.apps), 0);
    m.book.rules.push(Rule {
        first: Condition {
            trigger: Trigger::Title,
            mode: MatchMode::Contains,
            pattern: "proJECT".into(),
        },
        more: vec![],
        any: false,
        target: 2,
        off: false,
    });
    m.apps.titles.push("My Project – Editor".into());
    assert_eq!(m.book.desired(&m.apps), 2);
}

#[test]
fn events_and_rules_are_one_list() {
    use Line::*;

    let mut s = init();
    scene(&mut s);
    let b = &mut s.profiles.book;
    assert_eq!(b.lines(), [Event(1), Event(0), Rule(0), Rule(1)]);
    // A rule between the two events.
    b.arrange(&[Event(0), Rule(1), Event(1), Rule(0)]);
    assert_eq!(b.rules[0].first.pattern, "Code.exe");
    assert_eq!(b.lines(), [Event(0), Rule(0), Event(1), Rule(1)]);
    let mut apps = Apps::default();
    assert!(!b.above(1, &apps));
    apps.focused = "Code.exe".into();
    assert!(b.above(1, &apps) && !b.above(0, &apps));
    b.rules[0].off = true;
    assert!(!b.above(1, &apps));
    assert_eq!(b.desired(&apps), 0);
    b.order.rest = 2;
    assert_eq!(b.desired(&apps), 2);
    b.keep(|i, _| i != 0);
    assert_eq!(b.lines(), [Event(0), Event(1), Rule(0)]);
    assert_eq!(b.rules[0].first.pattern, "game.exe");
    // Both events may ask for the same place, and for one that is gone.
    b.order.events = vec![9, 9];
    assert_eq!(b.lines(), [Event(1), Rule(0), Event(0)]);
    b.fit(3);
    assert_eq!(b.lines(), [Event(1), Rule(0), Event(0), Event(2)]);
    b.drop_event(0);
    assert_eq!(b.lines(), [Event(0), Rule(0), Event(1)]);
    b.fit(1);
    assert_eq!(b.lines(), [Event(0), Rule(0)]);
}

#[test]
fn rules_read_like_sentences() {
    let mut s = init();
    scene(&mut s);
    let mut r = s.profiles.book.rules[1].clone();
    assert_eq!(sentence(&r), "When VS Code is in front");
    r.more = vec![Condition {
        trigger: Trigger::Running,
        mode: MatchMode::Contains,
        pattern: "blender.EXE".into(),
    }];
    let both = "When VS Code is in front and Blender is open";
    assert_eq!(sentence(&r), both);
    r.any = true;
    assert_eq!(sentence(&r), both.replace("and", "or"));
}

#[test]
fn delay_requires_stable_target() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.profiles;
    let t = Instant::now();
    m.apps.focused = "Code.exe".into();
    assert_eq!(m.ready(t, false), None);
    m.apps.names.push("game.exe".into());
    assert_eq!(m.ready(t + Duration::from_secs(1), false), None);
    assert_eq!(m.ready(t + Duration::from_millis(1999), false), None);
    assert_eq!(m.ready(t + Duration::from_secs(2), false), Some(1));
    m.current = 1;
    m.apps = Apps::default();
    m.book.delay = 0;
    assert_eq!(m.ready(t + Duration::from_secs(3), false), Some(0))
}

#[test]
fn overlay_preference_survives_restart_and_disconnect() {
    let root = std::env::temp_dir().join(format!("edge-output-{}", layout::fresh_id()));
    fs::create_dir(&root).unwrap();
    ROOT.with(|v| v.set(root.clone()).unwrap());
    let mut s = init();
    assert!(output::load().is_none());
    let screen = rune::Display {
        id: None,
        name: Some("Test screen".into()),
        size: (1600, 450),
        position: (100, 0),
        scale: 1.,
        primary: false,
    };
    refresh(&mut s, vec![screen.clone()]);
    s.active = true;
    output::remember(&mut s);
    let mut next = init();
    next.setup.pending_output = output::load();
    refresh(&mut next, Vec::new());
    assert!(output::requested(&next));
    assert!(!next.active);
    stop(&mut next);
    next.setup.pending_output = output::load();
    assert!(!output::requested(&next));
    let mut other = screen.clone();
    other.name = Some("Other".into());
    refresh(&mut next, vec![other, screen]);
    assert_eq!(next.selected, 1);
    assert!(!next.active);
    fs::remove_file(root.join("overlay.json")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn default_survives_copy_changes_restart_and_import() {
    let root = std::env::temp_dir().join(format!("edge-profiles-{}", layout::fresh_id()));
    fs::create_dir(&root).unwrap();
    ROOT.with(|v| v.set(root.clone()).unwrap());
    let mut s = init();
    s.sidebar.titles[0] = "Original".into();
    s.theme = 2;
    s.layouts[0][0].id = layout::fresh_id();
    let id = s.layouts[0][0].id;
    s.work.set(id, "Test source".into(), 1);
    save(&mut s);
    let before = fs::read(file(0, "layout.bin")).unwrap();
    initialize(&mut s);
    assert_eq!(s.profiles.book.profiles[0].name, "Default");
    begin(&mut s, Action::Copy);
    finish(&mut s);
    assert_eq!(s.profiles.current, 1, "{}", s.status.text);
    assert_eq!(s.work.config(id).unwrap().0, "Test source");
    assert_eq!(s.sidebar.titles[0], "Original");
    s.sidebar.titles[0] = "Other".into();
    s.theme = 5;
    save(&mut s);
    let mut s = init();
    initialize(&mut s);
    assert_eq!(s.theme, 5);
    assert_eq!(s.sidebar.titles[0], "Other");
    shortcut(&mut s, 1);
    assert_eq!(s.theme, 2);
    assert_eq!(s.sidebar.titles[0], "Original");
    let data = pack::pack(&s, &pack::What::Profile).unwrap().to_string();
    let data = backup::read(data.as_bytes()).ok().unwrap();
    unpack::add_profiles(&mut s, &data, &[0].into()).unwrap();
    switch(&mut s, 2, true);
    assert_eq!(s.profiles.current, 2);
    assert_eq!(s.sidebar.titles[0], "Original");
    begin(&mut s, Action::New);
    s.profiles.draft = rune::TextEdit::new("Blank");
    finish(&mut s);
    assert_eq!(s.profiles.current, 3);
    assert_eq!(s.layouts.len(), 1);
    assert_eq!(s.layouts[0], [] as [margo_ui_unpack::layout::Widget; 0]);
    let removed = s.profile;
    request_delete(&mut s);
    confirm_delete(&mut s);
    assert_eq!(s.profile, 0);
    assert_eq!(s.profiles.book.manual, Some(0));
    assert!(!file(removed, "").exists());
    let mut s = init();
    initialize(&mut s);
    assert_eq!(s.profiles.book.profiles.len(), 3);
    assert_eq!(fs::read(file(0, "layout.bin")).unwrap(), before);
    fs::remove_dir_all(root).unwrap()
}

#[test]
fn default_is_protected_even_after_rename() {
    let mut s = init();
    s.profiles.book.profiles[0].name = "Home".into();
    request_delete(&mut s);
    assert_eq!(s.profiles.delete_id, None);
    s.profiles.delete_id = Some(0);
    confirm_delete(&mut s);
    assert_eq!(s.profiles.book.profiles.len(), 1);
}

#[test]
fn focused_app_and_its_own_title_match_together() {
    let mut s = init();
    multi_scene(&mut s);
    save_rule(&mut s);
    let mut b: Book =
        serde_json::from_slice(&serde_json::to_vec(&s.profiles.book).unwrap()).unwrap();
    assert!(b.valid());
    let apps = &mut s.profiles.apps;
    apps.focused = "Code.exe".into();
    apps.focused_title = "Unrelated project".into();
    assert_eq!(
        b.desired(apps),
        0,
        "a matching background title must not count"
    );
    apps.focused_title = "margo - editor".into();
    assert_eq!(b.desired(apps), 2);
    apps.focused = "Browser.exe".into();
    assert_eq!(b.desired(apps), 0);
    b.rules[1].any = true;
    assert_eq!(b.desired(apps), 2);
    apps.focused_title.clear();
    assert_eq!(b.desired(apps), 0);
    apps.focused = "code.exe".into();
    assert_eq!(b.desired(apps), 2);
}

#[test]
fn duplicates_ignore_condition_order_and_use_rule_priority() {
    let mut s = init();
    multi_scene(&mut s);
    save_rule(&mut s);
    let m = &mut s.profiles;
    let mut copy = m.book.rules[1].clone();
    copy.target = 1;
    std::mem::swap(&mut copy.first, &mut copy.more[0]);
    assert!(copy.same_conditions(&m.book.rules[1]));
    copy.any = true;
    assert!(!copy.same_conditions(&m.book.rules[1]));
    copy.any = false;
    m.book.rules.push(copy);
    m.apps.focused = "Code.exe".into();
    m.apps.focused_title = "Margo".into();
    assert_eq!(m.book.desired(&m.apps), 2);
    m.book.rules.swap(1, 2);
    assert_eq!(m.book.desired(&m.apps), 1);
}

#[test]
fn condition_editor_preserves_other_values_and_blocks_empty_save() {
    let mut s = init();
    multi_scene(&mut s);
    s.profiles.add_condition();
    let list = s.profiles.draft_conditions();
    s.profiles.show_condition(list, 0);
    save_rule(&mut s);
    assert!(s.profiles.building);
    assert_eq!(s.profiles.pattern.text, "Code.exe");
    let list = s.profiles.draft_conditions();
    s.profiles.show_condition(list, 2);
    s.profiles.remove_condition();
    assert_eq!(s.profiles.pattern.text, "Margo");
    s.profiles.any = true;
    save_rule(&mut s);
    s.profiles.edit_rule(1);
    assert!(s.profiles.any);
    assert_eq!(s.profiles.other_conditions.len(), 1);
    s.profiles.remove_condition();
    save_rule(&mut s);
    assert!(s.profiles.book.rules[1].more.is_empty());
    assert_eq!(s.profiles.book.rules[1].first.pattern, "Margo");
}

#[test]
fn title_rules_and_backwards_compatibility() {
    let mut r: Rule =
        serde_json::from_str(r#"{"trigger":"Title","pattern":"[demo]","target":0}"#).unwrap();
    let mut apps = Apps::default();
    apps.titles.push("Editor [Demo]".into());
    assert!(apps.matches(&r));
    r.first.mode = MatchMode::Exact;
    assert!(!apps.matches(&r));
    r.first.mode = MatchMode::Ends;
    assert!(apps.matches(&r));
    r.first.mode = MatchMode::Starts;
    assert!(!apps.matches(&r));
    r.first.mode = MatchMode::Regex;
    r.first.pattern = "^(editor|viewer) ".into();
    assert!(apps.matches(&r));
    r.first.trigger = Trigger::FocusedTitle;
    assert!(!apps.matches(&r));
    apps.focused_title = "Viewer 1".into();
    assert!(apps.matches(&r));
    r.first.pattern = "(".into();
    assert!(!apps.matches(&r));
    let mut s = init();
    s.profiles.kind = Trigger::Title as usize;
    s.profiles.mode = MatchMode::Regex;
    s.profiles.pattern = rune::TextEdit::new("[");
    save_rule(&mut s);
    assert!(s.profiles.book.rules.is_empty());
    r.first.trigger = Trigger::NotRunning;
    r.first.pattern = "test.exe".into();
    apps.names = vec!["app.exe".into()];
    assert!(apps.matches(&r));
    apps.names.push("TEST.EXE".into());
    assert!(!apps.matches(&r));
}
