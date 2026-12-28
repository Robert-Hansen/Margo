use crate::*;
use margo_app::instruments::*;

#[test]
fn restores_values_and_rolls_over_only_daily_water() {
    let mut s = init();
    layout::instruments_scene(&mut s);
    s.layouts[0][5].mode = 4;
    s.layouts[0][6].kind = 42;
    let old = today() - 1;
    for id in 900..908 {
        s.sessions.0.lock().unwrap().insert(
            id,
            Session {
                scores: [2, 7],
                day: old,
                glasses: 4,
                number: 17,
                tempo: Some(110.),
                until: Some(chrono::Local::now().timestamp_millis() + 30_000),
                ..Default::default()
            },
        );
    }
    let bytes = serde_json::to_vec(&snapshot(&s)).unwrap();
    let mut layout_bytes = vec![];
    layout::encode(&s.layouts, &mut layout_bytes);
    let mut d = init();
    d.layouts = layout::decode(&layout_bytes).unwrap();
    restore(&mut d, serde_json::from_slice(&bytes).unwrap());
    rollover(&mut d);
    let mut values = d.sessions.0.lock().unwrap();
    assert_eq!(values[&905].glasses, 0);
    assert_eq!(values[&906].glasses, 4);
    assert_eq!(values[&904].scores, [2, 7]);
    assert_eq!(values[&907].tempo, Some(110.));
    assert_eq!(values[&900].number, 17);
    assert!(values[&900].until.unwrap() > chrono::Local::now().timestamp_millis());
    let v = values.get_mut(&905).unwrap();
    v.glasses = 2;
    assert!(!v.reset_if_due(today()));
    assert_eq!(v.glasses, 2);
}

#[test]
fn scoreboards_are_independent_across_views() {
    let mut s = init();
    layout::instruments_scene(&mut s);
    s.layouts[0][5].kind = 41;
    let shared = s.sessions.clone();
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.016);
    for id in [904, 905, 904] {
        let (x, y) = rt.find(&format!("action-{id}-home")).unwrap();
        rt.pointer_down(x, y);
        rt.frame(0.016);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }
    let sessions = shared.0.lock().unwrap();
    assert_eq!(sessions[&904].scores, [2, 0]);
    assert_eq!(sessions[&905].scores, [1, 0]);
}
