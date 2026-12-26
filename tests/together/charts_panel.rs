use crate::*;
use margo_app::charts::panel::*;

#[test]
fn chart_switch_undo_and_legacy_restore() {
    let mut s = init();
    scene(&mut s, false);
    s.layouts[0].truncate(1);
    let before = s.layouts[0][0];
    assert!(update(&mut s, true, |c| {
        c.view = 6;
        c.compare = false
    }));
    let after = s.layouts[0][0];
    assert_eq!(decode_face(after.face), Some((6, false)));
    let mut bytes = Vec::new();
    layout::encode(&s.layouts, &mut bytes);
    assert_eq!(layout::decode(&bytes).unwrap(), s.layouts);
    layout::undo(&mut s);
    assert_eq!(s.layouts[0][0], before);
    let restored = Config::load(&s, before);
    assert_eq!((restored.view, restored.count()), (0, 2));

    s.layouts[0][0].face = 0;
    restore_layouts(&mut s.layouts, &s.work);
    assert_eq!(s.layouts[0][0], after);
    assert!(update(&mut s, true, |c| c.view = 5));
    assert_eq!(Config::load(&s, s.layouts[0][0]).count(), 2);
    assert!(update(&mut s, true, |c| c.view = 1));
    assert_eq!(Config::load(&s, s.layouts[0][0]).count(), 1);
}

#[test]
fn preset_switch_and_duplicate_keep_independent_chart_sources() {
    let mut s = init();
    layout::chart_scene(&mut s);
    s.layouts[0].truncate(1);
    update(&mut s, true, |c| {
        c.view = 4;
        c.keys[0] = "used".into()
    });
    update(&mut s, false, |_| {});
    assert!(!enabled(s.layouts[0][0]));
    update(&mut s, true, |_| {});
    layout::duplicate(&mut s, 0);
    update(&mut s, true, |c| c.keys[0] = "free".into());
    let original = Config::load(&s, s.layouts[0][0]);
    let copy = Config::load(&s, s.layouts[0][1]);
    assert_eq!(original.keys[0], "used");
    assert_eq!(copy.keys[0], "free");
    assert_eq!(copy.view, 4);
}
