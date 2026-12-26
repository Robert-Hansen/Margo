use crate::*;
use margo_app::themes::motion::moving;
use margo_app::themes::motion::*;
use margo_app::themes::*;

#[test]
fn only_a_shown_screen_moves() {
    let mut s = init();
    s.looks.insert(s.names[0], Theme::called("neptune"));
    assert!(!on());
    let seen = |s: &Deck| {
        let place = place(s, false);
        moving(place, on)
    };
    assert!(seen(&s), "themes move unless they are told not to");
    assert!(!at_rest(|| seen(&s)), "small pictures stand still");
    s.chart_settings.still = true;
    assert!(!seen(&s));
    assert!(!on());
}
