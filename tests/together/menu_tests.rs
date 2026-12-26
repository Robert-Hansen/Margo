use crate::*;
use rune::{Key, KeyEvent, Runtime};

type Rt = Runtime<Deck>;

fn runtime(scene: fn(&mut Deck)) -> Rt {
    let mut s = init();
    scene(&mut s);
    let mut rt = Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.poll = Some(|s, t, tx| s.arrows.tick(t, tx));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Rt) {
    for _ in 0..4 {
        rt.frame(0.06);
    }
}

fn key(rt: &mut Rt, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
    settle(rt)
}

fn open(rt: &mut Rt, id: &str, right: bool) {
    let target = id.to_owned();
    rt.update(move |_, tx| tx.scroll_into_view(target));
    settle(rt);
    let (x, y) = rt.find(id).unwrap_or_else(|| panic!("missing {id}"));
    if right {
        rt.secondary_down(x, y);
        rt.secondary_up(x, y)
    } else {
        rt.pointer_down(x, y);
        rt.pointer_up(x, y)
    }
    settle(rt)
}

fn sensor(s: &mut Deck) {
    s.panel = 2;
    s.layouts[0] = layout::preset(0, &DEFAULT, true);
    layout::select(s, 0)
}

fn stocks(s: &mut Deck) {
    layout::work_scene(s);
    layout::select(s, 0);
    s.work.set(s.layouts[0][0].id, "NVO,MSFT".into(), 0);
}

#[test]
fn gauge_text_controls_are_independent() {
    let mut rt = runtime(|s| {
        layout::style_scene(s);
        s.edit.parts = true
    });
    for n in 0..6 {
        let before = rt.state.layouts[0][0].look.gauge;
        open(&mut rt, &format!("gauge-text-{n}-trigger"), false);
        key(&mut rt, Key::Down);
        key(&mut rt, Key::Enter);
        let after = rt.state.layouts[0][0].look.gauge;
        assert_ne!(before[n / 2], after[n / 2], "field {n}");
        for j in 0..3 {
            if n != 2 * j {
                assert_eq!(before[j].size, after[j].size);
            }
            if n != 2 * j + 1 {
                assert_eq!(before[j].weight, after[j].weight);
            }
        }
    }
}

#[test]
fn action_menu_focus_and_selection() {
    for (id, scene) in [
        ("match-type", profiles::regex_scene as fn(&mut Deck)),
        ("rule-type", profiles::regex_scene),
        ("manage-current", |s| {
            profiles::scene(s);
            s.profiles.all = true
        }),
        ("switch-delay", |s| {
            profiles::scene(s);
            s.profiles.all = true
        }),
        ("region2", sensor),
        ("nav2", sensor),
        ("type13", |s| {
            sensor(s);
            prefs::library(s)
        }),
    ] {
        let mut rt = runtime(scene);
        let context = !id.contains('-');
        let menu = if context { "widget-actions" } else { id };
        let trigger = if context {
            id.to_string()
        } else {
            format!("{id}-trigger")
        };
        let origin = if context {
            id.to_string()
        } else {
            format!("{id}-button")
        };
        open(&mut rt, &trigger, context);
        for (event, n) in [(None, 0), (Some(Key::Down), 1), (Some(Key::Up), 0)] {
            if let Some(k) = event {
                key(&mut rt, k)
            }
            assert_eq!(
                rt.presented_focus_key(),
                Some(format!("{menu}-item{n}").as_str()),
                "{id}"
            );
        }
        key(&mut rt, Key::Escape);
        assert_eq!(rt.presented_focus_key(), Some(origin.as_str()), "{id}");
        if context {
            open(&mut rt, id, true)
        } else {
            key(&mut rt, Key::Enter)
        }
        assert_eq!(
            rt.presented_focus_key(),
            Some(format!("{menu}-item0").as_str()),
            "{id}"
        );
        if id == "region2" {
            key(&mut rt, Key::Down)
        }
        key(&mut rt, Key::Enter);
        assert!(!rt.state.edit.menu_open());
        assert!(rt.find(&format!("{menu}-item0")).is_none(), "{id}");
        if id == "region2" {
            assert_eq!(rt.state.panel, WIDGETS)
        }
        if id == "nav2" {
            assert!(rt.state.sidebar.rename.is_some())
        }
    }
}

#[test]
fn dropdown_below_field_when_space_permits() {
    for (id, scene) in [
        ("sensor-a", sensor as fn(&mut Deck)),
        ("widget-font", |s| s.panel = 1),
    ] {
        let mut rt = runtime(scene);
        let trigger = format!("{id}-trigger");
        open(&mut rt, &trigger, false);
        let [_, y, _, h] = rt.presented(&trigger).unwrap().0;
        let [_, top, _, height] = rt.presented(&format!("{id}-content")).unwrap().0;
        assert!(
            top >= y + h - 1. && top + height <= 721.,
            "{id} {y} + {h}, menu {top} + {height}"
        );
    }
}

#[test]
fn accent_dialog_and_chart_tabs() {
    let mut rt = runtime(|s| s.panel = 1);
    open(&mut rt, "custom-color", false);
    assert!(rt.state.custom.open);
    key(&mut rt, Key::Escape);
    assert!(!rt.state.custom.open);
    open(&mut rt, "custom-color", false);
    rt.state.custom.draft = Some(rune_kit::Hsv::from_srgb8([23, 180, 210]));
    open(&mut rt, "accent-apply", false);
    assert_eq!(rt.state.custom.rgb, Some([23, 180, 210]));
    open(&mut rt, "look-finer", false);
    rt.update(|_, tx| tx.scroll_into_view("chart-markers"));
    settle(&mut rt);
    let old = rt.state.chart_settings.markers;
    open(&mut rt, "chart-markers", false);
    assert_ne!(rt.state.chart_settings.markers, old);
}

#[test]
fn select_keyboard() {
    for (id, scene) in [
        ("die-type", layout::dice_scene as fn(&mut Deck)),
        ("keyboard-layout", layout::keyboard_scene),
        ("sensor-a", sensor),
        ("sensor-b", |s| {
            sensor(s);
            s.edit.sensor = 1
        }),
        ("sensor-a", |s| charts::panel::scene(s, false)),
        ("sensor-b", |s| {
            charts::panel::scene(s, false);
            s.edit.sensor = 1
        }),
        ("source-lookup", stocks),
        ("drive", |s| {
            layout::drive_scene(s);
            s.data.drives = vec![("A".into(), 10, 5), ("B".into(), 10, 4)]
        }),
        ("widget-font", |s| {
            s.panel = 1;
            s.options.cards = options::STUDIO
        }),
        ("value-motion", stocks),
        ("folder-action", layout::wide_folder_scene),
        ("profiles", |s| {
            profiles::scene(s);
            s.panel = 2
        }),
        ("rule-profile", profiles::regex_scene),
        ("rule-source", profiles::regex_scene),
    ] {
        let mut rt = runtime(scene);
        open(&mut rt, &format!("{id}-trigger"), false);
        let active = |s: &Deck| {
            match id {
                "source-lookup" => s.lookup.menu.active(),
                "sensor-a" => s.sensors[0].active(),
                "sensor-b" => s.sensors[1].active(),
                "widget-font" => s.font_menu.active(),
                "value-motion" => s.motion_menu.active(),
                _ => s.keyboard_menu.active(),
            }
            .map(str::to_owned)
        };
        let first = active(&rt.state);
        key(&mut rt, Key::Down);
        let second = active(&rt.state);
        key(&mut rt, Key::Up);
        if first.is_some() {
            assert_ne!(first, second, "{id}");
            assert_eq!(first, active(&rt.state), "{id}")
        }
        key(&mut rt, Key::Escape);
        assert_eq!(
            rt.presented_focus_key(),
            Some(format!("{id}-value-trigger").as_str()),
            "{id}"
        );
        key(&mut rt, Key::Enter);
        assert_eq!(rt.presented_focus_key(), Some("input"), "{id}");
        key(&mut rt, Key::Down);
        key(&mut rt, Key::Enter);
        assert_ne!(rt.presented_focus_key(), Some("input"), "{id}");
        if id == "source-lookup" {
            assert_eq!(rt.state.work.current(rt.state.layouts[0][0].id), "MSFT")
        }
    }
}

#[test]
fn popup_entrances() {
    for (scene, trigger, popup) in [
        (sensor as fn(&mut Deck), "region2", "widget-actions-menu"),
        (layout::dice_scene, "die-type-trigger", "die-type-content"),
        (sensor, "", "quick-layer"),
    ] {
        let mut rt = runtime(scene);
        if trigger.is_empty() {
            rt.update(|s, _| commands::open(s));
        } else {
            let (x, y) = rt.find(trigger).unwrap();
            if trigger == "region2" {
                rt.secondary_down(x, y);
                rt.secondary_up(x, y)
            } else {
                rt.pointer_down(x, y);
                rt.pointer_up(x, y)
            }
        }
        rt.frame(0.01);
        rt.frame(0.04);
        let entering = rt.presented(popup).unwrap();
        let angle = |rt: &Rt| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("chevron") && e.path.contains("die-type"))
                .map(|e| rt.presented_pose(&e.path).unwrap().rotation().abs())
        };
        if trigger == "die-type-trigger" {
            let a = angle(&rt).unwrap();
            assert!(a > 0. && a < 0.5, "opening angle {a}");
            for _ in 0..3 {
                rt.update(|_, tx| tx.instant());
                rt.frame(0.04);
            }
            let mid = angle(&rt).unwrap();
            assert!((0.9..2.2).contains(&mid), "mid-turn {mid}");
        }
        settle(&mut rt);
        let settled = rt.presented(popup).unwrap();
        if trigger == "die-type-trigger" {
            assert!((angle(&rt).unwrap() - std::f32::consts::PI).abs() < 0.01);
        }
        assert!(
            entering.1 > 0. && entering.1 < settled.1,
            "{popup} must fade in"
        );
        assert!(entering.0[2] < settled.0[2], "{popup} must grow");
        assert_eq!(settled.1, 1.);
        if popup.ends_with("-menu") {
            assert!(
                rt.presented_pose(popup)
                    .unwrap()
                    .shadows()
                    .iter()
                    .all(|shadow| shadow.blur > 0.)
            );
        }
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Default::default(),
        });
        for _ in 0..5 {
            rt.frame(0.032);
        }
        if trigger == "die-type-trigger" {
            let mid = angle(&rt).unwrap();
            assert!((0.9..2.2).contains(&mid), "closing angle {mid}");
        }
        settle(&mut rt);
        assert!(rt.presented(popup).is_none());
        if trigger == "die-type-trigger" {
            assert!(angle(&rt).unwrap() < 0.01)
        }
    }
}

#[test]
fn widget_faces_switch_independently() {
    let mut rt = runtime(layout::faces_scene);
    for i in [2, 0, 1] {
        open(&mut rt, &format!("face-{i}"), false);
        assert_eq!(rt.state.layouts[0][0].face, i);
        assert_eq!(rt.state.layouts[0][1].face, 2);
    }
}

#[test]
fn chart_previews_browse_then_apply() {
    let mut rt = runtime(|s| charts::panel::scene(s, false));
    open(&mut rt, "chart-view-0", false);
    let initial = rt.state.layouts.clone();
    key(&mut rt, Key::Right);
    assert_eq!(rt.presented_focus_key(), Some("chart-view-1"));
    assert_eq!(initial, rt.state.layouts);
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.layouts[0][0].face, 4);
    for i in [2, 3, 4, 5, 6, 0] {
        open(&mut rt, &format!("chart-view-{i}"), false);
        assert_eq!(rt.state.layouts[0][0].face, 2 * i + 2);
        assert_eq!(rt.state.layouts[0][1], initial[0][1]);
    }
}
