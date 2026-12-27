use super::*;
use margo_ui_kit::own::{rows, watch as ask};
use settings::{apply, choose, opened};

/// The widgets of the open screen.
fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[s.page].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    el().size(w, h).children(widgets)
}

fn run(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

/// One widget that nobody has set up, and its number.
fn fresh() -> (Deck, u64) {
    let mut s = init();
    with(&mut s, vec![([0, 0, 24, 12], Kept::default())]);
    let id = s.layouts[0][0].id;
    (s, id)
}

#[test]
fn a_touch_shows_the_graph_and_the_ring_again() {
    let mut rt = run(rings);
    let id = rt.state.layouts[0][0].id;
    for turned in [true, false] {
        testing::tap(&mut rt, &format!("own-{id}"));
        assert_eq!(rt.state.own.lock().unwrap().turned(id), turned);
    }
}

#[test]
fn nobody_else_may_touch_it() {
    let rt = run(|s| {
        rings(s);
        s.access.viewer = true
    });
    let id = rt.state.layouts[0][0].id;
    assert!(rt.find(&format!("own-{id}")).is_none());
}

#[test]
fn a_key_never_stays_in_the_widget() {
    let (mut s, id) = fresh();
    s.own_setup.address = rune::TextEdit::new("api.example.com/now?appid=s3cret&q=Aarhus");
    apply(&mut s, id);
    let kept = read(&s, id);
    assert_eq!(
        kept.address,
        "https://api.example.com/now?appid={key}&q=Aarhus"
    );
    assert_eq!(s.own_setup.address.text, kept.address);
    s.own_setup.key = rune::TextEdit::new("s3cret");
    apply(&mut s, id);
    assert!(s.own_setup.key.text.is_empty());
    let (saved, file) = (s.work.config(id).unwrap().0, read(&s, id).file());
    assert!(!saved.contains("s3cret") && !file.contains("s3cret"));
}

#[test]
fn a_chosen_value_gives_a_name() {
    let (mut s, id) = fresh();
    let all = rows(&serde_json::json!({"wind_speed": 72, "gusts": 88}));
    choose(&mut s, id, &all[0]);
    let kept = read(&s, id);
    assert_eq!(kept.name, "Wind speed");
    assert_eq!(kept.value.as_deref(), Some("/wind_speed"));
    // A name that is there already stays.
    choose(&mut s, id, &all[1]);
    assert_eq!(read(&s, id).name, "Wind speed");
}

#[test]
fn a_file_asks_nobody_by_itself() {
    let (mut s, id) = fresh();
    let folder = std::env::temp_dir().join(format!("margo-own-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("widget.json");
    let made = Kept {
        address: "https://api.example.com/now".into(),
        value: Some("/a".into()),
        look: Look::Ring,
        ..Kept::default()
    };
    std::fs::write(&path, made.file()).unwrap();
    opened(&mut s, id, &path);
    let kept = read(&s, id);
    assert!(kept.address.is_empty());
    assert_eq!(s.own_setup.address.text, made.address);
    apply(&mut s, id);
    assert_eq!(read(&s, id), made);
    // Something else changes nothing.
    std::fs::write(&path, "[]").unwrap();
    opened(&mut s, id, &path);
    assert_eq!(read(&s, id), made);
    std::fs::remove_dir_all(folder).unwrap()
}

#[test]
fn made_up_answers_stay() {
    let mut s = init();
    whole(&mut s);
    let id = s.layouts[0][0].id;
    let wanted = [(id, read(&s, id))];
    ask(&s.own, &wanted, || i64::MAX / 2);
    let state = s.own.lock().unwrap();
    assert!(!state.busy(&wanted[0].1.address));
    assert!(state.value(&wanted[0].1).is_some());
}

#[test]
fn a_line_that_never_moves_has_room() {
    let point = |number| Point { at: 0, number };
    assert_eq!(graph::ends(&[point(5.), point(5.)]), [4., 6.]);
    assert_eq!(graph::ends(&[point(-50.), point(3.)]), [-50., 3.]);
}

#[test]
fn every_size_can_be_drawn() {
    for w in 6..=48 {
        for h in 4..=12 {
            if !layout::rect(kinds::OWN, 0, 0, w, h).legal() {
                continue;
            }
            for look in [Look::Number, Look::Graph, Look::Ring, Look::Text] {
                let rt = run(|s: &mut Deck| {
                    whole(s);
                    let mut kept = read(s, s.layouts[0][0].id);
                    kept.look = look;
                    with(s, vec![([0, 0, w, h], kept)])
                });
                let id = rt.state.layouts[0][0].id;
                assert!(rt.find(&format!("own-{id}")).is_some(), "{w} x {h}");
            }
        }
    }
}
