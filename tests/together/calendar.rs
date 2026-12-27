use crate::*;
use margo_app::calendar::*;

#[test]
fn a_meeting_is_announced_once() {
    let mut s = init();
    alert_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("meeting-join").is_some());
    rt.state.needs.settle();
    testing::tap(&mut rt, "meeting-dismiss");
    assert!(alert(&rt.state).is_none());
}
