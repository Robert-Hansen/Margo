use crate::*;

#[test]
fn a_window_button_acts_only_when_it_is_held() {
    fn view(_: &Deck, _: &mut Cx<Deck>) -> El {
        let kit = Kit::neutral(false);
        controls::hold(&kit, "Hold to clear", "hold-test", |s| {
            s.status = "gone".into()
        })
    }

    let mut s = init();
    s.status = "here".into();
    let mut rt = rune::Runtime::new(s, view, (400., 200.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "hold-test");
    assert_eq!(&*rt.state.status, "here");
    testing::hold(&mut rt, "hold-test");
    assert_eq!(&*rt.state.status, "gone");
}
