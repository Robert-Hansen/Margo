use super::*;
use rune::{Env, Runtime};

/// Some screens with a clock on each.
fn clocks(s: &mut Deck, n: usize) {
    s.layouts = vec![vec![layout::placed(kinds::CLOCK_FACE, 0, 0, 14, 6)]; n];
    s.names = (0..n).collect();
    s.sidebar.titles = vec![String::new(); n];
    s.swipe = Swipe::new(n);
}

fn opened(s: Deck) -> Runtime<Deck> {
    let mut rt = Runtime::new(s, crate::view, (1280., 800.), Env::new(true, 1.));
    rest(&mut rt);
    rt
}

fn rest(rt: &mut Runtime<Deck>) {
    for _ in 0..40 {
        rt.frame(0.016);
    }
}

fn pull(rt: &mut Runtime<Deck>, key: &str, dx: f32, dy: f32) {
    rest(rt);
    let (x, y) = rt.find(key).unwrap();
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_move(x + dx, y + dy);
    rt.frame(0.016);
    rt.pointer_up(x + dx, y + dy);
    rest(rt)
}

/// Moves the clock of the open screen, and says whether it went.
fn moves(rt: &mut Runtime<Deck>) -> bool {
    let page = rt.state.page;
    let before = rt.state.layouts[page].clone();
    pull(
        rt,
        &format!("region{}", kinds::CLOCK_FACE - kinds::SENSORS),
        200.,
        0.,
    );
    before != rt.state.layouts[page]
}

#[test]
fn widgets_move_after_a_screen_was_removed() {
    let mut s = init();
    clocks(&mut s, 3);
    s.panel = 2;
    let mut rt = opened(s);
    rt.update(|s, _| {
        s.remove = Some(2);
        remove_screen(s)
    });
    assert!(moves(&mut rt));
}

#[test]
fn widgets_and_screens_move_in_another_profile() {
    let mut s = init();
    profiles::scene(&mut s);
    s.panel = 2;
    let mut rt = opened(s);
    rt.update(|s, _| {
        profiles::switch(s, 1, false);
        clocks(s, 3)
    });
    assert_eq!(rt.state.profile, 1);
    assert!(moves(&mut rt));
    pull(&mut rt, "nav2", 0., 2. * screens::ROW);
    assert_eq!(rt.state.names, [1, 2, 0]);
}

#[test]
fn an_event_opens_the_same_screen_after_others_moved() {
    let mut s = init();
    clocks(&mut s, 4);
    s.scenes = scenes::State::of(vec![scenes::Scene {
        screen: Some(1),
        profile: Some(s.profile),
        ..Default::default()
    }]);
    let opens = |s: &Deck| s.scenes.scenes[0].screen.map(|p| s.names[p]);
    screens::reorder(&mut s, 1, 3);
    assert_eq!(opens(&s), Some(1));
    screens::reorder(&mut s, 0, 3);
    assert_eq!(opens(&s), Some(1));
    screens::reorder(&mut s, 3, 0);
    assert_eq!(opens(&s), Some(1));
    crate::screens::copy_screen(&mut s, 0);
    assert_eq!(opens(&s), Some(1));
    s.remove = Some(0);
    remove_screen(&mut s);
    assert_eq!(opens(&s), Some(1));
    s.remove = s.names.iter().position(|v| *v == 1);
    remove_screen(&mut s);
    assert_eq!(opens(&s), None);
}

/// Every row in view has its picture, and most of the others have none.
fn pictures(rt: &mut Runtime<Deck>) {
    rest(rt);
    let [_, top, _, high] = rt.presented("screen-list").unwrap().0;
    let width = LEFT - 44.;
    let mut drawn = 0;
    for (p, id) in rt.state.names.clone().into_iter().enumerate() {
        let [_, y, _, h] = rt.presented(&screens::row_key(&rt.state, p)).unwrap().0;
        let shown = rt.presented(&format!("thumb-side-{id}-{width}")).is_some();
        drawn += usize::from(shown);
        assert!(shown || y + h < top || y > top + high, "row {p} is empty");
    }
    assert!(drawn < 16, "{drawn} pictures");
}

#[test]
fn only_screens_in_view_are_drawn() {
    let mut s = init();
    profiles::scene(&mut s);
    clocks(&mut s, 40);
    s.panel = 2;
    let mut rt = opened(s);
    pictures(&mut rt);
    let (x, y) = rt.find("nav4").unwrap();
    for _ in 0..12 {
        rt.wheel(x, y, -150.);
        rest(&mut rt)
    }
    assert!(rt.state.sidebar.offset > 1000.);
    pictures(&mut rt);
    rt.update(|s, _| {
        profiles::switch(s, 1, false);
        clocks(s, 40)
    });
    pictures(&mut rt);
    rt.update(|s, _| clocks(s, 12));
    pictures(&mut rt);
}
