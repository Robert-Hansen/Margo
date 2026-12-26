use crate::*;
use margo_app::thresholds::*;

#[test]
fn gauge_color_target_is_independent_and_persistent() {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    let (x, y) = rt.find("threshold-target").unwrap();
    testing::tap(&mut rt, "threshold-guides");
    assert_eq!(
        rt.state.layouts[0][0].look.guides,
        1 << rt.state.edit.thresholds.slot.unwrap()
    );
    testing::tap(&mut rt, "threshold-arrows");
    assert_eq!(rt.state.layouts[0][0].look.hidden_arrows, 1);
    for (dx, target) in [
        (0., Target::Graphic),
        (92., Target::Number),
        (-92., Target::Both),
    ] {
        rt.pointer_down(x + dx, y);
        rt.pointer_up(x + dx, y);
        rt.frame(0.016);
        let mut data = Vec::new();
        layout::encode(&rt.state.layouts, &mut data);
        let look = layout::decode(&data).unwrap()[0][0].look;
        assert_eq!(
            look.targets,
            [target, Target::Both, Target::Both, Target::Both]
        );
        assert_eq!(look, rt.state.layouts[0][0].look);
    }
}

#[test]
fn chart_targets_are_saved_per_sensor() {
    let mut s = init();
    chart_target_scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    for _ in 0..5 {
        rt.frame(0.06);
    }
    testing::tap(&mut rt, "threshold-back");
    for _ in 0..5 {
        rt.frame(0.06);
    }
    testing::reach(&mut rt, "thresholds-1");
    for _ in 0..5 {
        rt.frame(0.06);
    }
    let (x, y) = rt.find("threshold-target").unwrap();
    testing::tap(&mut rt, "threshold-guides");
    assert_eq!(
        rt.state.layouts[0][0].look.guides,
        1 << rt.state.edit.thresholds.slot.unwrap()
    );
    testing::tap(&mut rt, "threshold-arrows");
    rt.pointer_down(x + 92., y);
    rt.pointer_up(x + 92., y);
    rt.frame(0.016);
    let mut data = Vec::new();
    layout::encode(&rt.state.layouts, &mut data);
    assert_eq!(layout::decode(&data).unwrap()[0][0].look.guides, 2);
    assert_eq!(layout::decode(&data).unwrap()[0][0].look.hidden_arrows, 2);
    assert_eq!(
        layout::decode(&data).unwrap()[0][0].look.targets,
        [Target::Graphic, Target::Number, Target::Both, Target::Both]
    );
}

#[test]
fn chart_threshold_editor_preserves_config() {
    let mut s = init();
    charts::panel::scene(&mut s, false);
    layout::select(&mut s, 0);
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    let settle = |rt: &mut rune::Runtime<Deck>| {
        for _ in 0..5 {
            rt.frame(0.06);
        }
    };
    settle(&mut rt);
    let item = rt.state.layouts[0][0];
    for slot in 0..2 {
        testing::reach(&mut rt, &format!("thresholds-{slot}"));
        settle(&mut rt);
        assert_eq!(rt.state.edit.thresholds.slot, Some(slot));
        rt.state.edit.thresholds.input = rune::TextEdit::new("41.2");
        testing::tap(&mut rt, "threshold-add");
        settle(&mut rt);
        let (key, rules) = source(&rt.state, item, slot);
        assert_eq!(count(&rules, slot, &key), 1);
        testing::tap(&mut rt, "threshold-back");
        settle(&mut rt);
    }
    let (key, rules) = source(&rt.state, item, 0);
    assert_eq!(key, "cpu");
    assert_eq!(rules.len(), 2);
    assert_eq!(rt.state.layouts[0][0], item);
}

#[test]
fn threshold_boundaries_sources_and_editor() {
    let mut s = init();
    scene(&mut s);
    let id = s.layouts[0][0].id;
    let (_, _, rules) = devices::readings(&s, id, 0);
    let mut sensor = s.data.gpu_metrics[0].clone();
    for (value, expected) in [
        (None, None),
        (Some(20.), Some(20.)),
        (Some(21.), None),
        (Some(70.), Some(70.)),
        (Some(85.), Some(85.)),
        (Some(99.), Some(85.)),
    ] {
        sensor.value = value;
        assert_eq!(active(&rules, 0, &sensor).map(|r| r.value), expected);
        assert!(active(&rules, 1, &sensor).is_none());
    }
    sensor.key = "cpu".into();
    assert!(active(&rules, 0, &sensor).is_none());
    for v in ["NaN", "20", "-1", "bad"] {
        s.edit.thresholds.input = rune::TextEdit::new(v);
        modify(&mut s, None);
        assert_ne!(s.edit.thresholds.error, "");
        assert_eq!(devices::readings(&s, id, 0).2.len(), 3);
    }
    open(&mut s, 0);
    s.edit.thresholds.input = rune::TextEdit::new("95,5");
    let global = s.custom.rgb;
    let mut rt = rune::Runtime::new(s, view, (1120., 720.), rune::Env::new(true, 1.));
    let settle = |rt: &mut rune::Runtime<Deck>| {
        for _ in 0..6 {
            rt.frame(0.05);
        }
    };
    settle(&mut rt);
    for key in ["threshold-color", "accent-apply", "threshold-add"] {
        testing::tap(&mut rt, key);
        settle(&mut rt);
    }
    assert_eq!(rt.state.custom.rgb, global);
    assert_eq!(devices::readings(&rt.state, id, 0).2[3].value, 95.5);
    testing::tap(&mut rt, "threshold-remove-0");
    assert_eq!(devices::readings(&rt.state, id, 0).2.len(), 3);
    devices::change(&mut rt.state, 0, 0, Some("cpu"), Some(1));
    let (_, flags, stored) = devices::readings(&rt.state, id, 0);
    assert_eq!(flags & 1, 1);
    assert_eq!(count(&stored, 0, "cpu"), 0);
    assert_eq!(count(&stored, 0, "gpu-temp"), 3);
}
