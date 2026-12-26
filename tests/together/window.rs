use crate::*;

#[test]
fn a_paused_player_draws_only_news() {
    use margo_app::ytm::Playback;

    let mut s = init();
    s.ytm.open = true;
    s.ytm.playback = Playback::Paused;
    assert!(ytm::frame_delay(&s.ytm) > 0, "it still listens");
    assert!(!window::hear(&mut s));
    s.ytm.playback = Playback::Playing;
    assert!(window::hear(&mut s));
}

#[test]
fn lyrics_draw_only_the_next_line() {
    use margo_app::ytm::Playback;

    let mut s = init();
    s.ytm.verse = true;
    s.ytm.playback = Playback::Playing;
    s.ytm.timed = vec![(0, "one".into()), (5000, "two".into())];
    window::hear(&mut s);
    s.ytm.ms = 4000;
    assert!(!window::hear(&mut s));
    s.ytm.ms = 5000;
    assert!(window::hear(&mut s));
    assert!(!window::hear(&mut s));
}

#[test]
fn a_message_that_goes_is_drawn() {
    let mut s = init();
    s.voice.messages.push(voice::Message {
        at: Instant::now()
            .checked_sub(Duration::from_secs(600))
            .unwrap(),
        serial: 1,
        title: "A".into(),
        body: String::new(),
        icon: None,
    });
    assert!(window::hear(&mut s));
    assert!(!window::hear(&mut s));
}

fn monitor(name: &str, size: (u32, u32), primary: bool) -> rune::Display {
    rune::Display {
        id: None,
        name: Some(name.into()),
        position: (0, 0),
        size,
        primary,
        scale: 1.,
    }
}

#[test]
fn monitor_and_tile_selection() {
    let mut s = init();
    let main = monitor("Primary", (3840, 2160), true);
    refresh(
        &mut s,
        vec![main.clone(), monitor("EDGE", (2560, 720), false)],
    );
    assert_eq!(s.selected, 1);
    assert!(!s.active);
    let mut rt = rune::Runtime::new(
        s,
        view,
        (1120., 720.),
        rune::Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    assert!(rt.find("desk0").is_none());
    tap(&mut rt, "open-displays");
    assert_eq!(rt.state.panel, 0);
    reach(&mut rt, "desk0");
    assert_eq!(rt.state.selected, 0);
    reach(&mut rt, "desk1");
    rt.state.active = true;
    refresh(&mut rt.state, vec![main]);
    assert!(!rt.state.active);
    reach(&mut rt, "prefs-close");
    assert_eq!(rt.state.panel, 2);
    reach(&mut rt, "nav3");
    tap(&mut rt, "pick5");
    assert_eq!(rt.state.pick, Some(5));
    tap(&mut rt, "library");
    assert_eq!(rt.state.panel, WIDGETS);
    assert!(rt.find("type13").is_some());
    reach(&mut rt, "library-close");
    assert_eq!(rt.state.panel, 3);
    // The screen itself has settings too, and lists its widgets.
    tap(&mut rt, "nav3");
    assert!(rt.find("widget-style").is_none());
    reach(&mut rt, "screen-widget-0");
    assert_eq!(rt.state.edit.selected, 0);
    tap(&mut rt, "widget-style");
    assert!(rt.state.edit.styling);
}

#[test]
fn every_page_of_preferences_opens_and_closes() {
    let mut rt = rune::Runtime::new(init(), view, (1000., 660.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, "preferences");
    for (key, panel) in [
        ("themes", THEMES),
        ("general", PREFS),
        ("displays", 0),
        ("style", 1),
        ("connections", CONNECTIONS),
        ("automation", PROFILES),
        ("backup", BACKUP),
        ("log", LOG),
    ] {
        reach(&mut rt, &format!("prefs-{key}"));
        assert_eq!(rt.state.panel, panel, "{key}");
    }
    reach(&mut rt, "prefs-close");
    assert_eq!(rt.state.panel, 2);
    for _ in 0..30 {
        rt.frame(0.016);
    }
    assert!(rt.find("prefs-close").is_none());
}

#[test]
fn a_widget_is_chosen_then_added() {
    let mut s = init();
    s.layouts[0].clear();
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, "library");
    reach(&mut rt, "type13");
    assert!(rt.state.layouts[0].is_empty(), "a tap only chooses");
    reach(&mut rt, "library-add");
    assert_eq!(rt.state.layouts[0][0].kind, kinds::WEATHER);
    assert!(!prefs::is_open(&rt.state));
    reach(&mut rt, "undo");
    assert_eq!(rt.state.layouts[0], [] as [margo_app::layout::Widget; 0]);
    reach(&mut rt, "redo");
    assert_eq!(rt.state.layouts[0].len(), 1);
    reach(&mut rt, "remove");
    assert_eq!(rt.state.layouts[0], [] as [margo_app::layout::Widget; 0]);
    // Without room there are other places.
    for p in 0..rt.state.layouts.len() {
        rt.state.layouts[p] = vec![layout::placed(kinds::IMAGE, 0, 0, 48, 12)];
    }
    let screens = rt.state.layouts.len();
    reach(&mut rt, "library");
    reach(&mut rt, "place-new");
    reach(&mut rt, "library-add");
    assert_eq!(rt.state.layouts.len(), screens + 1);
    assert_eq!(rt.state.layouts[screens].len(), 1);
    assert_eq!(rt.state.page, screens);
}

#[test]
fn a_widget_under_the_screen_goes_into_the_free_space() {
    let mut s = init();
    s.layouts[0] = vec![layout::placed(kinds::IMAGE, 0, 0, 38, 12)];
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("free-space").is_some());
    reach(&mut rt, "shelf12");
    assert_eq!(rt.state.layouts[0][1].kind, kinds::CLOCK_FACE);
    assert!(rt.state.layouts[0][1].x >= 38);
    assert_eq!(rt.state.panel, 2, "no window was needed");
    // A full screen leads to the other places.
    rt.state.layouts[0] = vec![layout::placed(kinds::IMAGE, 0, 0, 48, 12)];
    rt.state.edit.shelf = library::TIME;
    rt.invalidate();
    rt.frame(0.016);
    assert!(rt.find("free-space").is_none());
    reach(&mut rt, "shelf12");
    assert_eq!(rt.state.panel, WIDGETS);
    assert_eq!(rt.state.edit.choice.kind, kinds::CLOCK_FACE);
}

#[test]
fn a_widget_goes_to_another_screen_or_in_place_of_another() {
    let mut s = init();
    let full =
        |s: &mut Deck, p: usize| s.layouts[p] = vec![layout::placed(kinds::IMAGE, 0, 0, 48, 12)];
    full(&mut s, 0);
    full(&mut s, 1);
    s.layouts[2] = vec![layout::placed(kinds::IMAGE, 0, 0, 24, 12)];
    prefs::library(&mut s);
    s.edit.choice.kind = kinds::WEATHER;
    let places: Vec<_> = layout::spots(&s).iter().map(|v| v.place).collect();
    use layout::Place::*;
    assert_eq!(places, [Screen(2), Instead(0), New]);
    layout::place_choice(&mut s);
    assert_eq!((s.page, s.layouts[2].len()), (2, 2));
    assert_eq!(s.layouts[2][1].kind, kinds::WEATHER);
    select_page(&mut s, 0);
    prefs::swap(&mut s, 0);
    layout::place_choice(&mut s);
    assert_eq!(s.layouts[0].len(), 1);
    assert_eq!(s.layouts[0][0].kind, kinds::WEATHER);
    layout::undo(&mut s);
    assert_eq!(s.layouts[0][0].kind, kinds::IMAGE);
}

#[test]
fn music_bar_keeps_browsing_and_transport_independent() {
    let mut s = init();
    ytm::scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, "ytm-expand");
    assert!(rt.state.ytm.expanded);
    tap(&mut rt, "ytm-play");
    assert!(rt.state.ytm.expanded);
    tap(&mut rt, "ytm-expand");
    assert!(!rt.state.ytm.expanded);
    tap(&mut rt, "ytm-card-1");
    assert!(!rt.state.ytm.expanded);
}

#[test]
fn youtube_music_opens_and_returns_to_widgets() {
    let mut s = init();
    music::scene(&mut s);
    s.layouts[0][0].kind = ytm::KIND;
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, "ytm-open");
    assert!(rt.state.ytm.open);
    tap(&mut rt, "ytm-back");
    assert!(!rt.state.ytm.open);
}

#[test]
fn music_tile_expands_and_returns() {
    let mut s = init();
    music::scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, "music-open");
    assert!(rt.state.music.open);
    for _ in 0..30 {
        rt.frame(0.016);
    }
    tap(&mut rt, "music-close");
    assert!(!rt.state.music.open);
    assert_eq!(rt.state.page, 0);
}

#[test]
fn folder_taps_swipes_and_actions() {
    let mut s = init();
    layout::folder_scene(&mut s);
    let id = s.layouts[0][0].id;
    let key = format!("folder-{id}");
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    tap(&mut rt, &key);
    assert_eq!(rt.state.folder.open, Some(id));
    let start = rt.presented("folder-popup").unwrap();
    for _ in 0..30 {
        rt.frame(0.016);
    }
    let end = rt.presented("folder-popup").unwrap();
    assert_ne!(start, end, "the folder should animate");
    rt.pointer_down(80., 160.);
    rt.pointer_up(80., 160.);
    for _ in 0..30 {
        rt.frame(0.016);
    }
    assert!(rt.state.folder.open.is_none());
    tap(&mut rt, &key);
    for _ in 0..30 {
        rt.frame(0.016);
    }
    tap(&mut rt, "shortcut-3");
    assert_eq!(rt.state.page, 1);
    assert_eq!(rt.state.folder.open, Some(id));
    tap(&mut rt, "shortcut-3");
    assert_eq!(rt.state.page, 2);
    assert_eq!(rt.state.folder.open, Some(id));
    rt.pointer_down(80., 160.);
    rt.pointer_up(80., 160.);
    rt.frame(0.016);
    assert!(rt.state.folder.open.is_none());
    rt.state.page = 0;
    rt.state.swipe.position(0, 0., None);
    for _ in 0..40 {
        rt.frame(0.016);
    }
    let (x, y) = rt.find(&key).unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x + 780., y);
    rt.pointer_up(x + 780., y);
    rt.frame(0.016);
    assert_eq!(rt.state.page, 2);
    assert!(rt.state.folder.open.is_none());
}

#[test]
fn swipe_over_timer_does_not_activate_it() {
    let mut s = init();
    s.slots = DEFAULT;
    s.page = 1;
    let mut rt = rune::Runtime::new(
        s,
        overlay,
        (2560., 720.),
        rune::Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    let (x, y) = rt.find("timer5").unwrap();
    for (dx, dy) in [(12., 140.), (45., 2.), (140., 180.)] {
        rt.pointer_down(x, y);
        rt.pointer_move(x + dx, y + dy);
        rt.pointer_up(x + dx, y + dy);
        rt.frame(0.016);
        assert_eq!(rt.state.page, 1);
        assert!(rt.state.end.is_none());
    }
    rt.pointer_down(x, y);
    rt.pointer_move(x - 720., y + 10.);
    rt.pointer_up(x - 720., y + 10.);
    rt.frame(0.016);
    assert_eq!(rt.state.page, 2);
    assert!(rt.state.end.is_none());
    for _ in 0..45 {
        rt.frame(0.016);
    }
    rt.pointer_down(180., 230.);
    rt.pointer_move(920., 230.);
    rt.pointer_up(920., 230.);
    rt.frame(0.016);
    assert_eq!(rt.state.page, 1);
    for _ in 0..45 {
        rt.frame(0.016);
    }
    tap(&mut rt, "timer5");
    assert!(rt.state.end.is_some());
}

#[test]
fn dashboard_inspector_and_slider() {
    let mut s = init();
    s.options.scroll = false;
    let env = rune::Env {
        system_dark: true,
        scale: 1.,
    };
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), env);
    rt.frame(0.);
    tap(&mut rt, "nav2");
    tap(&mut rt, "region2");
    assert_eq!(rt.state.region, 2);
    assert!(rt.find("clock").is_some());
    tap(&mut rt, "region3");
    assert!(rt.find("units").is_some());
    let mut s = init();
    s.options.scroll = false;
    s.data.channels.push(telemetry::Channel {
        id: "Output:test".into(),
        name: "Test".into(),
        level: 0.1,
        muted: false,
    });
    let mut rt = rune::Runtime::new(
        s,
        overlay,
        (2560., 720.),
        rune::Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    let (x, y) = rt.find("volume-Output:test").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_move(x, y + 60.);
    rt.pointer_up(x, y + 60.);
    rt.frame(0.016);
    assert_eq!(rt.state.data.channels[0].level, 0.1);
    let width = rt.presented("volume-Output:test").unwrap().0[2];
    let target = x + width * (694. - 54.) / 694. * 0.25;
    rt.pointer_down(x, y);
    rt.pointer_move(target, y);
    rt.frame(0.016);
    assert!(
        (rt.state.data.channels[0].level - 0.75).abs() < 0.01,
        "drag value {}",
        rt.state.data.channels[0].level
    );
    assert!(rt.find("volume-tip").is_some());
    rt.pointer_up(target, y);
    rt.frame(0.016);
    assert!(rt.find("volume-tip").is_none());
    assert_eq!(rt.state.page, 0);
    assert!((0.72..0.77).contains(&rt.state.data.channels[0].level));
    rt.pointer_down(700., 120.);
    rt.pointer_move(60., 120.);
    rt.pointer_up(60., 120.);
    rt.frame(0.016);
    assert_eq!(rt.state.page, 1);
}

#[test]
fn search_opens_with_the_keyboard() {
    let mut rt = rune::Runtime::new(init(), view, (890., 640.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.frame(0.);
    let mut ev = rune::KeyEvent {
        key: rune::Key::Command('k'),
        mods: Default::default(),
    };
    ev.mods.cmd = true;
    rt.key(ev);
    rt.frame(0.06);
    assert!(rt.state.commands.open());
}

#[test]
fn sidebar_overflow() {
    let mut s = init();
    while s.layouts.len() < 30 {
        add_screen(&mut s);
    }
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let settle = |rt: &mut rune::Runtime<Deck>| {
        for _ in 0..90 {
            rt.frame(0.016);
        }
    };
    let bounds = |rt: &rune::Runtime<Deck>, key: &str| rt.presented(key).unwrap().0;
    let [x, y, w, h] = bounds(&rt, "screen-list");
    let bottom = 640. / rt.state.zoom.get();
    assert!(h > 100. && y + h <= bottom - 60., "list at {y}, height {h}");
    let footer = bounds(&rt, "preferences");
    rt.wheel(x + w / 2., y + 40., -4000.);
    settle(&mut rt);
    let last = bounds(&rt, "nav31");
    assert!(
        last[1] >= y && last[1] + last[3] <= y + h + 1.,
        "last {last:?}, list {y} {h}"
    );
    assert_eq!(bounds(&rt, "preferences"), footer);
    let (sx, sy) = rt.find("nav31").unwrap();
    rt.pointer_down(sx, sy);
    rt.frame(0.016);
    rt.pointer_move(sx, sy - 3. * screens::ROW);
    rt.frame(0.016);
    rt.pointer_up(sx, sy - 3. * screens::ROW);
    settle(&mut rt);
    assert_eq!(rt.state.names[26], 29);
    assert_eq!(rt.state.page, 26);
    rt.wheel(x + w / 2., y + 40., 4000.);
    settle(&mut rt);
    assert!((bounds(&rt, "nav2")[1] - y).abs() < 1.);
    tap(&mut rt, "add-screen");
    settle(&mut rt);
    let added = bounds(&rt, "nav32");
    assert!(
        added[1] >= y && added[1] + added[3] <= y + h + 1.,
        "new {added:?}"
    );
    rt.update(|s, _| confirm_remove(s, s.page));
    settle(&mut rt);
    let [left, top, width, height] = bounds(&rt, "remove-dialog");
    let k = rt.state.zoom.get();
    assert!(
        ((left + width / 2.) * k - 445.).abs() < 1. && ((top + height / 2.) * k - 320.).abs() < 1.
    );
    tap(&mut rt, "cancel-remove");
    settle(&mut rt);
    assert!(rt.state.remove.is_none());
    assert_eq!(rt.state.layouts.len(), 31);
    rt.update(|s, _| confirm_remove(s, s.page));
    settle(&mut rt);
    tap(&mut rt, "confirm-remove");
    settle(&mut rt);
    assert_eq!(rt.state.layouts.len(), 30);
}

#[test]
fn remove_and_filter() {
    let mut s = init();
    s.panel = 2;
    let original = s.layouts[2].clone();
    confirm_remove(&mut s, 0);
    assert_eq!(s.layouts.len(), 3);
    remove_screen(&mut s);
    confirm_remove(&mut s, 0);
    remove_screen(&mut s);
    assert_eq!(s.layouts.len(), 1);
    assert_eq!(s.layouts[0], original);
    assert_eq!(display_name(&s, 0), "Stats");
    confirm_remove(&mut s, 0);
    assert!(s.remove.is_none());
    let mut bytes = Vec::new();
    layout::encode(&s.layouts, &mut bytes);
    assert_eq!(layout::decode(&bytes).unwrap(), s.layouts);
    prefs::library(&mut s);
    s.search = rune::TextEdit::new("keyboard");
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("type20").is_some());
    assert!(rt.find("type6").is_none());
}

#[test]
fn output_pages() {
    let mut rt = rune::Runtime::new(
        init(),
        overlay,
        (2560., 720.),
        rune::Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    assert!(rt.find("page2").is_none());
    rt.pointer_down(800., 300.);
    rt.pointer_move(1600., 300.);
    rt.frame(0.016);
    let x = |rt: &rune::Runtime<Deck>, key: &str| rt.presented(key).unwrap().0[0];
    assert!((x(&rt, "canvas0") - 800.).abs() < 1.);
    assert!((x(&rt, "canvas2") + 1760.).abs() < 1.);
    rt.pointer_up(1600., 300.);
    rt.frame(0.016);
    let mid = x(&rt, "canvas2");
    assert!((-1760.1..0.).contains(&mid), "{mid}");
    for _ in 0..50 {
        rt.frame(0.016);
    }
    assert!(x(&rt, "canvas2").abs() < 1.);
    assert_eq!(rt.state.page, 2);
    assert!(rt.find("toggle").is_none());
}

#[test]
fn own_style_shows_a_screen_that_has_it() {
    let mut s = init();
    let first = s.names[0];
    s.looks.insert(first, themes::Theme::called("neptune"));
    s.panel = 1;
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let says = |rt: &rune::Runtime<Deck>, text: &str| {
        let mut all = rt.elements().into_iter().filter_map(|e| e.text);
        all.any(|t| t.contains(text))
    };
    let second = display_name(&rt.state, 1);
    assert!(says(
        &rt,
        &format!("This is {second}. Screens with a theme")
    ));
    rt.update(|s, _| {
        for name in s.names.clone() {
            s.looks.insert(name, themes::Theme::called("neptune"));
        }
    });
    rt.frame(0.1);
    assert!(says(&rt, "All your screens have a theme."));
}
