use crate::*;
use margo_app::extras::*;
use std::path::PathBuf;

#[test]
fn recent_button_visibility() {
    let mut s = init();
    layout::media_scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (890., 640.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("choose-file").is_some() && rt.find("recent").is_none());
    rt.state.tools.recent.push(PathBuf::from("a.png"));
    rt.invalidate();
    rt.frame(0.016);
    assert!(rt.find("recent").is_some());
    rt.state.tools.browsing = true;
    forget(&mut rt.state, Some(0));
    rt.invalidate();
    rt.frame(0.016);
    assert!(
        !rt.state.tools.browsing && rt.find("recent").is_none() && rt.find("choose-file").is_some()
    );
}
