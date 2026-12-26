use crate::*;
use margo_app::devices::*;

#[test]
fn a_sensor_gets_a_name_of_its_own() {
    let mut s = init();
    layout::sensors_scene(&mut s);
    layout::select(&mut s, 0);
    s.panel = 2;
    let mut rt = rune::Runtime::new(s, view, (1280., 800.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt.frame(0.1);
    testing::reach(&mut rt, "sensor-label-0");
    rt.paste("My graphics card");
    rt.frame(0.1);
    let id = rt.state.layouts[0][0].id;
    assert_eq!(labels(&rt.state, id)[0], "My graphics card");
    // Other changes keep it, and it is still in the field after a visit elsewhere.
    let s = &mut rt.state;
    change(s, 0, 0, None, Some(1));
    let (keys, style, rules) = readings(s, id, 0);
    store(s, id, keys.clone(), style, rules);
    layout::select(s, 0);
    assert_eq!(s.edit.labels[0].text.clone(), "My graphics card");
    change(s, 0, 0, Some(&keys[0]), None);
    assert_eq!(labels(s, id)[0], "My graphics card");
    // Another sensor starts with its own name.
    change(s, 0, 0, Some("free"), None);
    assert!(labels(s, id)[0].is_empty() && s.edit.labels[0].text.is_empty());
    relabel(s, 0, 1, "  ");
    assert!(labels(s, id)[1].is_empty(), "spaces are no name");
}
