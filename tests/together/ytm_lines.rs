use crate::*;
use margo_app::ytm::lines::scene;
use margo_app::ytm::lines::*;

#[test]
fn the_widget_gets_lyrics_without_the_player() {
    let mut s = init();
    scene(&mut s);
    s.ytm.lyrics = None;
    s.ytm.asking = false;
    s.ytm.follow(false);
    assert!(!s.ytm.asking);
    s.ytm.follow(true);
    assert!(s.ytm.asking);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("lyrics-widget").is_some());
}

#[test]
fn the_next_line_glides_into_the_middle() {
    let view = |now: &usize, _: &mut Cx<usize>| {
        themes::motion::enter(themes::motion::Place::Display, false);
        let lines = ["one", "two", "three", "four"].map(|t| (0, t.to_string()));
        verse(&lines, *now, "song", [470., 200., 1.])
    };
    let mut rt = rune::Runtime::new(1, view, (470., 200.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let place = |rt: &rune::Runtime<usize>| rt.find("verse-song-2").unwrap().1;
    let below = place(&rt);
    rt.update(|now, tx| {
        *now = 2;
        tx.instant()
    });
    rt.frame(0.016);
    rt.frame(0.1);
    let moving = place(&rt);
    for _ in 0..90 {
        rt.frame(0.016);
    }
    let middle = place(&rt);
    assert!(
        below > moving && moving > middle,
        "{below} {moving} {middle}"
    );
}
