use crate::*;
use margo_app::screens::*;

#[test]
fn lifted_row_tracks_grab_and_neighbors_slide() {
    let mut rt = rune::Runtime::new(init(), view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("nav2").unwrap();
    let center = |rt: &rune::Runtime<Deck>, key: &str| rt.find(key).unwrap().1;
    rt.pointer_down(x, y - 10.);
    rt.frame(0.016);
    rt.pointer_move(x, y + 40.);
    rt.frame(0.016);
    assert!(
        (center(&rt, "nav2") - y - 50.).abs() < 1.,
        "held {}",
        center(&rt, "nav2") - y
    );
    rt.frame(0.032);
    let middle = center(&rt, "nav3") - y;
    assert!(middle > 0. && middle < ROW, "neighbor {middle}");
    for _ in 0..28 {
        rt.frame(0.016);
    }
    assert!((center(&rt, "nav3") - y).abs() < 1.);
    assert_eq!(rt.state.names, [0, 1, 2]);
    rt.pointer_up(x, y + 40.);
    for _ in 0..28 {
        rt.frame(0.016);
    }
    assert_eq!(rt.state.names, [1, 0, 2]);
    assert!((center(&rt, "nav2") - y - ROW).abs() < 1.);
}

#[test]
fn drag_past_viewport() {
    let mut s = init();
    while s.layouts.len() < 25 {
        add_screen(&mut s);
    }
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("nav2").unwrap();
    let [_, top, _, h] = rt.presented("screen-list").unwrap().0;
    let edge = top + h - 5.;
    rt.pointer_down(x, y);
    rt.frame(0.016);
    for i in 0..28 {
        rt.pointer_move(x + (i % 2) as f32, edge);
        rt.frame(0.016);
    }
    for _ in 0..4 {
        rt.frame(0.016);
    }
    let held = rt.find("nav2").unwrap().1;
    assert!(
        (held - (top + h - ROW / 2. - 2.)).abs() < 1.,
        "held {held}, bottom {}",
        top + h
    );
    let to = rt.state.sidebar.target(rt.state.sidebar.drag.unwrap());
    assert!(to > 5, "target {to}");
    rt.pointer_up(x, edge);
    rt.frame(0.016);
    assert_eq!(rt.state.names[to], 0);
}

#[test]
fn drag_and_rename() {
    let mut s = init();
    s.panel = 2;
    let original = s.layouts[0].clone();
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (x, y) = rt.find("nav2").unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x, y + 2. * ROW);
    rt.frame(0.016);
    rt.pointer_up(x, y + 2. * ROW);
    rt.frame(0.016);
    assert_eq!(rt.state.names, [1, 2, 0]);
    assert_eq!(rt.state.layouts[2], original);
    assert_eq!(rt.state.page, 2);
    begin(&mut rt.state, 2);
    rt.state.sidebar.draft = rune::TextEdit::new(" Åben ");
    finish(&mut rt.state);
    let mut data = Vec::new();
    write_titles(&mut data, &rt.state.sidebar.titles);
    data.extend(b"NAME");
    data.extend([0; 12]);
    assert_eq!(read_titles(&data, 3)[2], "Åben");
}
