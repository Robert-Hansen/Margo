use crate::*;
use margo_app::layout::*;

/// Preferences opens with a short movement.
fn settle(rt: &mut rune::Runtime<Deck>) {
    for _ in 0..30 {
        rt.frame(0.016);
    }
}

fn motion(rt: &mut rune::Runtime<Deck>, key: &str, dx: f32, dy: f32) {
    let (x, y) = rt.find(key).unwrap_or_else(|| panic!("missing {key}"));
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x + dx, y + dy);
    rt.frame(0.016);
    rt.pointer_up(x + dx, y + dy);
    rt.frame(0.016);
}

#[test]
fn keyboard_move_and_context() {
    let mut s = init();
    s.panel = 2;
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    rt.frame(0.);
    let (x, y) = rt.find("region2").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    rt.key(rune::KeyEvent {
        key: rune::Key::Function(10),
        mods: rune::Mods {
            shift: true,
            ..Default::default()
        },
    });
    rt.frame(0.016);
    assert!(rt.state.edit.menu.is_some());
    rt.key(rune::KeyEvent {
        key: rune::Key::Escape,
        mods: Default::default(),
    });
    rt.frame(0.016);
    assert!(rt.state.edit.menu.is_none());
    let before = rt.state.layouts.clone();
    let (to, _) = positions(&rt.state, 0).pop().unwrap();
    move_to(&mut rt.state, 0, to);
    assert_ne!(before, rt.state.layouts);
    undo(&mut rt.state);
    assert_eq!(before, rt.state.layouts);
}

#[test]
fn preview_hover_and_context_actions() {
    for library in [false, true] {
        let mut s = init();
        s.layouts = (0..3).map(|p| preset(p, &DEFAULT, true)).collect();
        s.panel = 2;
        if library {
            prefs::library(&mut s)
        }
        let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        settle(&mut rt);
        let (x, y) = rt.find(if library { "type13" } else { "region2" }).unwrap();
        rt.pointer_move(x, y);
        rt.frame(0.016);
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        rt.frame(0.016);
        assert!(rt.state.edit.menu.is_some());
        assert_eq!(rt.state.layouts[0].len(), 5);
    }
}

#[test]
fn wide_folder_shrinks_without_losing_items() {
    let mut s = init();
    wide_folder_scene(&mut s);
    s.layouts[0].truncate(1);
    let id = s.layouts[0][0].id;
    for (width, columns) in [(9, 3), (10, 4), (12, 4), (13, 5), (22, 8), (24, 8)] {
        s.layouts[0][0].w = width;
        assert_eq!(s.layouts[0][0].folder_columns(), columns)
    }
    let mut data: serde_json::Value = serde_json::from_str(&s.work.config(id).unwrap().0).unwrap();
    let items = data["items"].as_array_mut().unwrap();
    *items = items.iter().cycle().take(24).cloned().collect();
    s.work.set(id, data.to_string(), 0);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("folder-item-23").unwrap();
    let k = rt.state.zoom.get();
    assert!(x * k < 890. && y * k < 640.);
    rt.state.layouts[0][0].w = 6;
    rt.state.folder.open = Some(id);
    let mut rt = rune::Runtime::new(rt.state, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("shortcut-23").is_some());
}

#[test]
fn sensors_grow_remove_and_undo() {
    let mut s = init();
    s.panel = 2;
    s.layouts[0].clear();
    add(&mut s, 10);
    assert_eq!(s.layouts[0][0].mode, 1);
    assert_eq!(
        library_plan(&[], 10, 8., 6., [0.5; 2], false).unwrap()[0].mode,
        1
    );
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    assert!(rt.find("sensor-remove-0").is_none());
    for n in 2..=4 {
        testing::tap(&mut rt, "sensor-add");
        for _ in 0..15 {
            rt.frame(0.016);
        }
        let item = rt.state.layouts[0][0];
        assert_eq!(item.mode.count_ones(), n);
        assert!(item.legal() && item.w >= 4 * n as i32);
    }
    assert!(rt.find("sensor-add").is_none());
    devices::change(&mut rt.state, 0, 3, Some("free"), Some(1));
    let full = rt.state.layouts[0].clone();
    sensor_count_change(&mut rt.state, None);
    assert_eq!(rt.state.layouts[0], full);
    // One is open at a time, and now it is the newest.
    assert!(rt.find("sensor-field-0").is_none());
    testing::reach(&mut rt, "sensor-0");
    assert!(rt.find("sensor-field-3").is_none());
    testing::reach(&mut rt, "sensor-remove-0");
    assert_eq!(rt.state.layouts[0][0].mode, 14);
    let mut bytes = Vec::new();
    encode(&rt.state.layouts, &mut bytes);
    assert_eq!(decode(&bytes).unwrap(), rt.state.layouts);
    let (keys, flags, _) = devices::readings(&rt.state, full[0].id, 0);
    assert_eq!(keys[3], "free");
    assert_eq!(flags & 8, 8);
    undo(&mut rt.state);
    assert_eq!(rt.state.layouts[0], full);
}

#[test]
fn widget_style_roundtrip_and_reset() {
    let mut s = init();
    style_scene(&mut s);
    let mut bytes = Vec::new();
    s.layouts[0][0].look.text = Some([230, 241, 245]);
    for (i, t) in s.layouts[0][0].look.gauge.iter_mut().enumerate() {
        t.size = 80 + i as u8 * 20;
        t.weight = i as u8 + 1;
    }
    assert_eq!(
        s.layouts[0][2].look.gauge,
        [studio::GaugeText::default(); 3]
    );
    if let Some(f) = rune_text::installed_families().first() {
        s.layouts[0][0].look.family = Some(rune::Family::intern(f.name()));
    }
    encode(&s.layouts, &mut bytes);
    assert_eq!(decode(&bytes).unwrap(), s.layouts);
    assert!(decode(&bytes[..bytes.len() - 1]).is_none());
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    let global = rt.state.custom.rgb;
    testing::tap(&mut rt, "style-text");
    for _ in 0..18 {
        rt.frame(0.016);
    }
    testing::tap(&mut rt, "accent-apply");
    assert_eq!(rt.state.custom.rgb, global);
    for _ in 0..18 {
        rt.frame(0.016);
    }
    testing::reach(&mut rt, "style-reset");
    assert_eq!(rt.state.layouts[0][0].look, studio::Look::default());
    assert_eq!(rt.state.layouts[0][2].look.thickness, 3);
}

#[test]
fn layout_limits_fit_every_face_at_both_extremes() {
    for kind in (0..DETAILS.len()).filter(|k| {
        faces::names(*k).is_some()
            || matches!(
                *k,
                kinds::CLOCK
                    | kinds::CALENDAR
                    | kinds::CLOCK_FACE
                    | kinds::WEATHER
                    | kinds::MIXER
                    | kinds::MUSIC
            )
    }) {
        for f in 0..=if kinds::is_clock(kind) { 3 } else { 2 } {
            let mut r = rect(kind, 0, 0, 0, 0);
            match kind {
                kinds::CLOCK | kinds::CLOCK_FACE => r.style = f,
                kinds::CALENDAR | kinds::WEATHER | kinds::MUSIC if f == 2 => continue,
                kinds::CALENDAR | kinds::WEATHER | kinds::MIXER | kinds::MUSIC => r.mode = f,
                _ => r.face = f,
            }
            let [a, b, c, d] = r.bounds();
            for w in a..=COLS {
                for h in b..=ROWS {
                    r.w = w;
                    r.h = h;
                    r.constrain();
                    assert!(r.legal() && r.w <= c && r.h <= d, "{r:?} from {w}x{h}");
                    let once = r;
                    r.constrain();
                    assert_eq!(r, once);
                }
            }
            for (w, h) in [(a, b), (c, d)] {
                r.w = w;
                r.h = h;
                r.constrain();
                let mut state = init();
                state.layouts = vec![vec![r]];
                let mut rt =
                    rune::Runtime::new(state, overlay, (2560., 720.), rune::Env::new(true, 1.));
                rt.frame(0.);
                assert!(rt.presented("widget0").is_some(), "{r:?}");
            }
        }
    }
}

#[test]
fn chart_shapes_size_and_render_at_both_limits() {
    let mut state = init();
    charts::panel::scene(&mut state, false);
    state.layouts[0].truncate(1);
    let mut rt = rune::Runtime::new(state, overlay, (2560., 720.), rune::Env::new(true, 1.));
    for code in 1..=14 {
        let mut r = rt.state.layouts[0][0];
        r.face = code;
        let [a, b, c, d] = r.bounds();
        for w in a..=COLS {
            for h in b..=ROWS {
                let mut trial = Widget { w, h, ..r };
                trial.constrain();
                assert!(trial.legal(), "{code} {trial:?}");
            }
        }
        for (w, h) in [(a, b), (c, d)] {
            r.w = w;
            r.h = h;
            r.constrain();
            rt.state.layouts[0][0] = r;
            rt.invalidate();
            rt.frame(0.);
            assert!(rt.presented("widget0").is_some());
            let mut bytes = Vec::new();
            encode(&rt.state.layouts, &mut bytes);
            assert_eq!(decode(&bytes).unwrap(), rt.state.layouts);
        }
    }
    assert_eq!(charts::panel::limits(11), charts::panel::limits(12));
    for view in [0, 1, 2, 3, 4, 6] {
        let (one, _, _) = charts::panel::limits(1 + view * 2).unwrap();
        let (two, _, _) = charts::panel::limits(2 + view * 2).unwrap();
        assert!(one[1] < two[1] && one[3] < two[3]);
    }
}

#[test]
fn size_ranges_and_rendering() {
    for kind in (0..DETAILS.len()).filter(|k| *k != kinds::EMPTY) {
        let [a, b, c, d] = limits(kind, false);
        assert!(!rect(kind, 0, 0, a - 1, b).fits(&[], None));
        assert!(!rect(kind, 0, 0, c + 1, d).fits(&[], None));
        assert!(!rect(kind, 0, 0, a, b - 1).fits(&[], None));
        assert!(!rect(kind, 0, 0, c, d + 1).fits(&[], None));
        for w in a..=c {
            for h in b..=d {
                let r = rect(kind, 0, 0, w, h);
                assert_eq!(
                    r.fits(&[], None),
                    w <= r.max_width() && h <= r.max_height(),
                    "{kind} {w} {h}"
                );
            }
        }
        for (w, h) in [(a, b), (c, d), (a, d), (c, b)] {
            let mut state = init();
            let mut widget = rect(kind, 0, 0, w, h);
            widget.constrain();
            assert!(widget.legal());
            state.layouts = vec![vec![widget], vec![], vec![]];
            let mut rt =
                rune::Runtime::new(state, overlay, (2560., 720.), rune::Env::new(true, 1.));
            rt.frame(0.);
            let bounds = rt.presented("widget0").unwrap().0;
            assert!(bounds[2] > 0. && bounds[3] > 0., "{kind}");
        }
    }
}

#[test]
fn library_drag_moves_neighbors_only_after_drop() {
    let mut s = init();
    prefs::library(&mut s);
    s.layouts[0] = vec![rect(kinds::SENSORS, 0, 0, 16, 6)];
    let before = s.layouts.clone();
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    settle(&mut rt);
    let (x, y) = rt.find("type13").unwrap();
    let (a, b) = rt.find("widget0").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x + 20., y - 6.);
    rt.frame(0.016);
    assert!(rt.find("snap-grid").is_some());
    let held = rt.find("library-lift").unwrap();
    assert!(
        (held.0 - x - 20.).abs() < 1. && (held.1 - y + 6.).abs() < 1.,
        "held {held:?} from {x},{y}"
    );
    rt.pointer_move(a, b);
    rt.frame(0.016);
    let plan = rt
        .state
        .edit
        .moving
        .as_ref()
        .unwrap()
        .proposed
        .clone()
        .unwrap();
    assert_ne!(plan[0], before[0][0]);
    assert_eq!(plan[1].kind, kinds::WEATHER);
    let mut out = init();
    out.layouts = before.clone();
    let mut output = rune::Runtime::new(out, overlay, (2560., 720.), rune::Env::new(true, 1.));
    output.frame(0.);
    let origin = output.find("widget0").unwrap();
    let live = rt.state.edit.live_preview();
    output.update(move |s, tx| {
        s.edit.mirror_preview(live);
        tx.animated()
    });
    output.frame(0.016);
    assert!(output.find("snap-grid").is_some());
    assert!(output.find("drop-slot").is_some());
    let ghost = output.find("library-lift").unwrap();
    assert!(
        (ghost.0 - origin.0).abs() < 2. && (ghost.1 - origin.1).abs() < 2.,
        "ghost {ghost:?} origin {origin:?}"
    );
    output.frame(0.032);
    assert!(output.find("widget0").unwrap().1 > origin.1);
    assert_eq!(output.state.layouts, before);
    rt.pointer_move(5., 715.);
    rt.frame(0.016);
    let cleared = rt.state.edit.live_preview();
    assert!(cleared.is_none());
    output.update(move |s, tx| {
        s.edit.mirror_preview(cleared);
        tx.instant()
    });
    output.frame(0.016);
    assert!(output.find("library-lift").is_none());
    assert!(output.find("snap-grid").is_none());
    assert!(output.find("drop-slot").is_none());
    assert_eq!(output.find("widget0").unwrap(), origin);
    rt.pointer_move(a, b);
    rt.frame(0.016);
    assert!(rt.find("drop-slot").is_some());
    assert!(rt.find("snap-grid").is_some());
    rt.frame(0.032);
    let mid = rt.find("widget0").unwrap();
    assert!(
        mid.1 > b && mid.1 < b + rt.state.edit.bounds[3] / 2.,
        "mid {mid:?} from {a},{b}"
    );
    assert_eq!(rt.state.layouts, before);
    rt.pointer_up(a, b);
    rt.frame(0.016);
    assert_eq!(rt.state.layouts[0], plan);
    assert!(rt.find("library-lift").is_none());
    undo(&mut rt.state);
    assert_eq!(rt.state.layouts, before);
}

#[test]
fn library_drag_cancel_and_full_screen() {
    let mut s = init();
    prefs::library(&mut s);
    let before = s.layouts.clone();
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    settle(&mut rt);
    let (x, y) = rt.find("type13").unwrap();
    let (a, b) = rt.find("widget0").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(a, b);
    rt.frame(0.016);
    assert!(rt.state.edit.moving.as_ref().unwrap().proposed.is_none());
    assert!(rt.state.edit.live_preview().is_none());
    rt.pointer_move(x, y);
    rt.frame(0.016);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    assert!(rt.state.edit.moving.is_none());
    assert_eq!(rt.state.layouts, before);
}

#[test]
fn drag_preview_matches_release_and_undo() {
    let mut s = init();
    s.panel = 2;
    let before = s.layouts[0].clone();
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    let (x, y) = rt.find("region0").unwrap();
    let other = rt.find("widget2").unwrap().0;
    let dx = other - x - 16.;
    rt.pointer_down(x - 8., y);
    rt.frame(0.016);
    rt.pointer_move(x - 8. + dx, y + 4.);
    rt.frame(0.016);
    let mut out = init();
    out.layouts[0] = before.clone();
    let mut output = rune::Runtime::new(out, overlay, (2560., 720.), rune::Env::new(true, 1.));
    output.frame(0.);
    let origin = output.find("widget0").unwrap();
    let neighbor = output.find("widget2").unwrap();
    let [_, _, w, h] = rt.state.edit.bounds;
    let plan = rt.state.edit.live_preview();
    output.update(move |s, tx| {
        s.edit.mirror_preview(plan);
        tx.animated()
    });
    output.frame(0.016);
    let pos = output.find("widget0").unwrap();
    assert!(
        (pos.0 - origin.0 - dx * 2560. / w).abs() < 1.
            && (pos.1 - origin.1 - 4. * 720. / h).abs() < 1.,
        "{pos:?} from {origin:?}"
    );
    output.frame(0.032);
    assert!(output.find("snap-grid").is_some());
    assert!(output.find("drop-slot").is_some());
    let shifted = output.find("widget2").unwrap().0;
    assert!(shifted > origin.0 && shifted < neighbor.0, "{shifted}");
    assert_eq!(output.state.layouts[0], before);
    output.update(|s, tx| {
        s.edit.mirror_preview(None);
        tx.instant()
    });
    output.frame(0.016);
    assert_eq!(output.find("widget0").unwrap(), origin);
    assert!(output.find("snap-grid").is_none());
    assert!(output.find("drop-slot").is_none());
    assert_eq!(output.find("widget2").unwrap(), neighbor);
    let held = rt.find("widget0").unwrap();
    assert!(
        (held.0 - x - dx).abs() < 1. && (held.1 - y - 4.).abs() < 1.,
        "held {held:?} expected {} {}",
        x + dx,
        y + 4.
    );
    rt.frame(0.032);
    let mid = rt.find("widget2").unwrap().0;
    assert!(mid > x && mid < other, "mid {mid} from {other} to {x}");
    for _ in 0..30 {
        rt.frame(0.016);
    }
    assert!((rt.find("widget2").unwrap().0 - x).abs() < 1.);
    assert_eq!(rt.state.layouts[0], before);
    let shown = rt
        .state
        .edit
        .moving
        .as_ref()
        .unwrap()
        .proposed
        .clone()
        .unwrap();
    rt.pointer_up(x - 8. + dx, y + 4.);
    rt.frame(0.016);
    assert_eq!(rt.state.layouts[0], shown);
    assert!(rt.state.edit.moving.is_none());
    undo(&mut rt.state);
    assert_eq!(rt.state.layouts[0], before);
}

#[test]
fn grid_fades_on_both_surfaces() {
    for preview in [true, false] {
        let mut s = init();
        s.panel = 2;
        let mut rt = rune::Runtime::new(
            s,
            if preview { view } else { overlay },
            (1120., 720.),
            rune::Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.frame(0.016);
        let toggle = move |s: &mut Deck, show: bool| {
            let plan = show.then(|| MovePreview {
                index: 0,
                source: DragSource::Resize,
                proposed: Some(s.layouts[0].clone()),
            });
            if preview {
                s.edit.moving = plan
            } else {
                s.edit.mirror_preview(plan)
            }
        };
        let opacity = |rt: &rune::Runtime<Deck>| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("snap-grid"))
                .map_or(0., |e| e.opacity)
        };
        rt.update(move |s, tx| {
            toggle(s, true);
            tx.instant()
        });
        rt.frame(0.016);
        let start = opacity(&rt);
        rt.frame(0.048);
        let mid = opacity(&rt);
        assert!(start < mid && mid < 1., "enter {preview}: {start}, {mid}");
        for _ in 0..14 {
            rt.frame(0.016);
        }
        assert!(opacity(&rt) > 0.99);
        rt.update(move |s, tx| {
            toggle(s, false);
            tx.animated()
        });
        rt.frame(0.016);
        rt.frame(0.048);
        let exit = opacity(&rt);
        assert!(exit > 0. && exit < 1., "exit {preview}: {exit}");
        rt.update(move |s, tx| {
            toggle(s, true);
            tx.instant()
        });
        rt.frame(0.016);
        assert!(
            opacity(&rt) > exit - 0.2,
            "reentry {preview}: {}",
            opacity(&rt)
        );
        rt.update(move |s, tx| {
            toggle(s, false);
            tx.animated()
        });
        for _ in 0..16 {
            rt.frame(0.016);
        }
        assert_eq!(opacity(&rt), 0.);
    }
}

#[test]
fn resize_moves_chain_and_commits_preview() {
    for corner in [1, 2] {
        let mut s = init();
        s.panel = 2;
        let mut before = vec![
            rect(kinds::IMAGE, 0, 0, 12, 12),
            rect(kinds::IMAGE, 12, 0, 12, 12),
            rect(kinds::IMAGE, 24, 0, 12, 12),
        ];
        for r in &mut before {
            r.id = fresh_id()
        }
        if corner == 2 {
            for r in &mut before {
                r.x = COLS - r.x - r.w;
            }
        }
        s.layouts[0] = before.clone();
        let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt.frame(0.016);
        let key = format!("resize0-{corner}");
        let (x, y) = rt.find(&key).unwrap();
        let other = rt.find("widget2").unwrap().0;
        let width = rt.presented("widget0").unwrap().0[2];
        let dx = rt.state.edit.bounds[2] / 12. * if corner == 1 { 1. } else { -1. };
        rt.pointer_down(x, y);
        rt.frame(0.016);
        rt.pointer_move(x + dx, y);
        rt.frame(0.016);
        let shown = rt
            .state
            .edit
            .moving
            .as_ref()
            .unwrap()
            .proposed
            .clone()
            .unwrap();
        assert_eq!(shown[0].w, 16);
        let mut out = init();
        out.layouts[0] = before.clone();
        let mut output = rune::Runtime::new(out, overlay, (2560., 720.), rune::Env::new(true, 1.));
        output.frame(0.);
        let original_width = output.presented("widget0").unwrap().0[2];
        let neighbor = output.find("widget2").unwrap().0;
        output
            .state
            .edit
            .mirror_preview(rt.state.edit.live_preview());
        output.update(|_, tx| tx.instant());
        output.frame(0.016);
        assert!(output.find("snap-grid").is_some());
        assert!(output.presented("widget0").unwrap().0[2] > original_width + 200.);
        assert!((output.find("widget2").unwrap().0 - neighbor).abs() > 200.);
        assert_eq!(output.state.layouts[0], before);
        output.state.edit.mirror_preview(None);
        output.update(|_, tx| tx.instant());
        output.frame(0.016);
        assert!(output.find("snap-grid").is_none());
        assert_eq!(output.presented("widget0").unwrap().0[2], original_width);
        assert!(rt.find("snap-grid").is_some());
        assert!((rt.presented("widget0").unwrap().0[2] - width - dx.abs()).abs() < 1.);
        assert!((rt.find(&key).unwrap().0 - x - dx).abs() < 1.);
        rt.frame(0.032);
        let progress = (rt.find("widget2").unwrap().0 - other) / dx;
        assert!(progress > 0. && progress < 1., "progress {progress}");
        assert_eq!(rt.state.layouts[0], before);
        rt.pointer_move(x, y);
        rt.frame(0.016);
        assert_eq!(
            rt.state.edit.moving.as_ref().unwrap().proposed.as_ref(),
            Some(&before)
        );
        rt.pointer_move(x + dx, y);
        rt.frame(0.016);
        rt.pointer_up(x + dx, y);
        rt.frame(0.016);
        assert_eq!(rt.state.layouts[0], shown);
        assert!(rt.state.edit.moving.is_none());
        undo(&mut rt.state);
        assert_eq!(rt.state.layouts[0], before);
    }
}

#[test]
fn feedback_and_toss() {
    let mut s = init();
    s.panel = 2;
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("resize0-1").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x - 130., y);
    rt.frame(0.016);
    assert!(rt.find("snap-grid").is_some());
    assert_eq!(rt.state.edit.limit, "Minimum width");
    rt.pointer_up(x - 130., y);
    rt.frame(0.016);
    assert!(rt.find("snap-grid").is_none());
    let mut s = init();
    s.layouts[0] = vec![rect(kinds::COIN, 0, 0, 8, 6)];
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let id = rt.state.layouts[0][0].id;
    motion(&mut rt, &format!("flip-{id}"), 0., 0.);
    let first = rt.state.sessions.number(id);
    assert!(first > 1);
    // A second touch waits until the coin has landed.
    motion(&mut rt, &format!("flip-{id}"), 0., 0.);
    assert_eq!(rt.state.sessions.number(id), first);
}

#[test]
fn extra_screens() {
    let mut s = init();
    add_screen(&mut s);
    assert_eq!(s.page, 3);
    assert_eq!(s.layouts[3], [] as [margo_app::layout::Widget; 0]);
    add(&mut s, 6);
    let mut bytes = Vec::new();
    encode(&s.layouts, &mut bytes);
    assert_eq!(decode(&bytes).unwrap(), s.layouts);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.pointer_down(1100., 300.);
    rt.pointer_move(220., 300.);
    rt.pointer_up(220., 300.);
    rt.frame(0.016);
    assert_eq!(rt.state.page, 0)
}

#[test]
fn audio_views() {
    for mode in [1, 2] {
        let mut s = init();
        for id in ["Output:x", "Input:y", "app1"] {
            s.data.channels.push(telemetry::Channel {
                id: id.into(),
                name: "Device".into(),
                level: 0.6,
                muted: false,
            })
        }
        let mut r = rect(kinds::MIXER, 0, 0, 12, 4);
        assert!(!r.legal());
        r.mode = mode;
        assert!(r.legal());
        s.layouts[0] = vec![r];
        let mut bytes = Vec::new();
        encode(&s.layouts, &mut bytes);
        assert_eq!(decode(&bytes).unwrap(), s.layouts);
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        for key in ["volume-Output:x", "volume-Input:y"] {
            assert_eq!(rt.find(key).is_some(), mode == 1)
        }
        assert_eq!(rt.find("volume-app1").is_some(), mode == 2);
    }
}

#[test]
fn mixer_sizes() {
    let mut s = init();
    for id in ["Output:x", "Input:y", "app1", "app2", "app3"] {
        s.data.channels.push(telemetry::Channel {
            id: id.into(),
            name: "Very long application or device name for testing".into(),
            level: 0.6,
            muted: false,
        })
    }
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    for (w, h) in [(12, 9), (16, 12), (24, 9)] {
        for style in 0..=1 {
            for a in 0..3 {
                for b in 0..3 {
                    let mut r = rect(kinds::MIXER, 0, 0, w, h);
                    r.style = style;
                    rt.state.layouts[0] = vec![r];
                    rt.state.options.device_size = a;
                    rt.state.options.app_size = b;
                    rt.invalidate();
                    rt.frame(0.016);
                    let [x, y, width, height] = rt.presented("widget0").unwrap().0;
                    let mut last = y;
                    for key in ["volume-Output:x", "volume-Input:y", "volume-app1"] {
                        let [left, top, bw, bh] = rt.presented(key).unwrap().0;
                        assert!(
                            left > x
                                && left + bw < x + width
                                && top > last
                                && top + bh < y + height,
                            "{key} {a} {b} {w} {h}"
                        );
                        last = top + bh;
                    }
                }
            }
        }
    }
}

#[test]
fn resize_insert_move_swap_and_restore() {
    let mut s = init();
    s.layouts = (0..3).map(|p| preset(p, &DEFAULT, true)).collect();
    s.panel = 2;
    let mut rt = rune::Runtime::new(
        s,
        view,
        (1490., 860.),
        rune::Env {
            system_dark: true,
            scale: 1.,
        },
    );
    rt.frame(0.);
    rt.frame(0.016);
    let original = rt.state.layouts.clone();
    motion(&mut rt, "resize0-1", -142., 0.);
    assert_eq!(rt.state.layouts[0][0].w, 8);
    motion(&mut rt, "region0", 143., 0.);
    assert_eq!(rt.state.layouts[0][0].x, 8);
    motion(&mut rt, "region0", 345., 0.);
    assert_eq!(rt.state.layouts[0][0].x, 16);
    assert_eq!(rt.state.layouts[0][2].x, 8);
    motion(&mut rt, "library", 0., 0.);
    rt.state.edit.category = library::OFTEN;
    rt.invalidate();
    settle(&mut rt);
    let (x, y) = rt.find("type60").unwrap();
    let [left, top, w, h] = rt.state.edit.bounds;
    motion(&mut rt, "type60", left + w / 12. - x, top + h / 4. - y);
    assert_eq!(rt.state.layouts[0].len(), 6);
    assert_eq!(rt.state.layouts[0][5].kind, kinds::FOLDER);
    assert_eq!(rt.state.layouts[1..], original[1..]);
    let mut bytes = Vec::new();
    encode(&rt.state.layouts, &mut bytes);
    assert_eq!(decode(&bytes).unwrap(), rt.state.layouts);
    assert!(decode(&bytes[..bytes.len() - 1]).is_none());
    motion(&mut rt, "nav3", 0., 0.);
    assert_eq!(rt.state.page, 1);
    select(&mut rt.state, 0);
    rt.invalidate();
    rt.frame(0.016);
    motion(&mut rt, "resize0-1", 0., -70.);
    assert!(rt.state.layouts[1][0].h < 12);
    assert_eq!(rt.state.layouts[0].len(), 6);
}

#[test]
fn the_grid_follows_the_display() {
    let mut s = init();
    let display = |size| rune::Display {
        id: None,
        name: Some("EDGE".into()),
        size,
        position: (0, 0),
        scale: 1.,
        primary: false,
    };
    let wide = s.layouts.clone();
    refresh(&mut s, vec![display((720, 2560))]);
    assert!(s.tall && s.layouts.iter().flatten().all(|r| r.tall));
    refresh(&mut s, vec![]);
    assert!(s.tall, "an unplugged display says nothing");
    refresh(&mut s, vec![display((2560, 720))]);
    assert!(!s.tall);
    for (a, b) in s.layouts.iter().flatten().zip(wide.iter().flatten()) {
        assert_eq!(a.cells(), b.cells())
    }
}
