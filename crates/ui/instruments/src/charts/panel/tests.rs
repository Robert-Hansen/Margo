use super::*;

#[test]
fn chart_targets_keep_samples_and_directions_independent() {
    use thresholds::Target;

    let mut s = init();
    thresholds::chart_scene(&mut s);
    let sensors = devices::catalogue(&s);
    for mut r in s.layouts[0].clone() {
        for target in [Target::Both, Target::Graphic, Target::Number] {
            r.look.targets[0] = target;
            let [a, b] = Config::load(&s, r).preview_series(&s, &sensors);
            assert!(a.has_thresholds && a.marked("CPU").starts_with('↑'));
            assert_eq!(a.bands.empty(), target == Target::Number);
            assert_eq!(a.color(false).is_some(), target != Target::Graphic);
            assert!(a.color(true).is_some());
            let mut hidden = r;
            hidden.look.hidden_arrows = 1;
            hidden.look.guides = 1;
            let [x, y] = Config::load(&s, hidden).preview_series(&s, &sensors);
            assert_eq!(x.marked("CPU"), "CPU");
            assert!(y.show_arrows);
            assert!(a.guides.is_empty() && y.guides.is_empty());
            assert_eq!(x.guides.len(), 1);
            assert!((x.guides[0].0 - x.norm(55.)).abs() < 0.001);
            assert_eq!(x.color(false), a.color(false));
            assert_eq!(x.bands.empty(), a.bands.empty());
            assert!(!b.bands.empty() && b.color(false).is_none());
        }
    }
}

#[test]
fn thresholds_follow_raw_values_and_slots_across_views() {
    let mut s = init();
    thresholds::chart_scene(&mut s);
    let sensors = devices::catalogue(&s);
    for r in &s.layouts[0] {
        let c = Config::load(&s, *r);
        let [a, b] = c.preview_series(&s, &sensors);
        assert!(a.marked("CPU").starts_with('↑') && b.color(false).is_none());
        assert_ne!(a.color(false), b.color(false));
    }
    let r = s.layouts[0][0];
    let mut c = Config::load(&s, r);
    c.keys[0] = "ram".into();
    assert!(c.series(&s, &sensors, 0).color(false).is_none());
    s.activity.sensors.0.push_back(Arc::new(HashMap::new()));
    assert!(c.series(&s, &sensors, 1).color(false).is_none());
    let mut legacy = serde_json::to_value(&c).unwrap();
    legacy.as_object_mut().unwrap().remove("rules");
    assert!(
        serde_json::from_value::<Config>(legacy)
            .unwrap()
            .rules
            .is_empty()
    );
}

#[test]
fn previews_follow_selected_keys_period_and_new_samples() {
    let mut s = init();
    let sensors = devices::catalogue(&s);
    let mut c = Config {
        labels: Default::default(),
        look: Default::default(),
        rules: Vec::new(),
        keys: ["ram".into(), "cpu".into()],
        period: 0,
        compare: true,
        view: 0,
    };
    s.activity.sensors = History::default();
    for i in 0..20 {
        let mut frame = HashMap::from([("ram".to_owned(), i as f32)]);
        if i % 2 == 0 {
            frame.insert("cpu".into(), 50.);
        }
        s.activity.sensors.0.push_back(Arc::new(frame));
    }
    let [a, b] = c.preview_series(&s, &sensors);
    assert_eq!(a.data.len(), 15);
    assert_eq!(a.data[0], Some(5.));
    assert_eq!(a.reading(), "19 %");
    assert_eq!(b.reading(), "Unavailable");
    assert_eq!(a.paired_points(&b).len(), 7);
    let (_, low, high) = plot(&s, &a, 3, 15, 70., 16., 0.68, false).unwrap();
    assert_eq!(low, "Low 5");
    assert!(high.ends_with("High 19"));
    c.period = 1;
    c.keys.swap(0, 1);
    s.activity.sensors.0.push_back(Arc::new(HashMap::from([
        ("cpu".into(), 25.),
        ("ram".into(), 75.),
    ])));
    let [x, y] = c.preview_series(&s, &sensors);
    assert_eq!(x.data.len(), 21);
    assert_eq!(x.reading(), "25 %");
    assert_eq!(x.paired_points(&y).last(), Some(&[25., 75.]));
    c.keys[1] = "missing".into();
    let [x, y] = c.preview_series(&s, &sensors);
    assert_eq!(x.paired_points(&y), [] as [[f32; 2]; 0]);
    assert!(plot(&s, &y, 3, 30, 70., 16., 0.68, true).is_none());
}
