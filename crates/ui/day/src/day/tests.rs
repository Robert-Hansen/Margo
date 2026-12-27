use super::*;
use rune::el;

fn view(s: &Deck, cx: &mut rune::Cx<Deck>) -> El {
    let (w, h) = cx.window_size();
    let widgets = s.layouts[0].iter().map(|r| {
        let [x, y, w, h] = r.pixels(w, h);
        el().absolute(x, y).child(draw(s, *r, w, h, false))
    });
    el().size(w, h).children(widgets)
}

fn show(scene: impl Fn(&mut Deck)) -> rune::Runtime<Deck> {
    let mut s = init();
    scene(&mut s);
    let mut rt = rune::Runtime::new(s, view, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    rt
}

fn key(rt: &rune::Runtime<Deck>, name: &str) -> String {
    format!("{name}-{}", rt.state.layouts[0][0].id)
}

fn has(rt: &rune::Runtime<Deck>, name: &str) -> bool {
    rt.find(&key(rt, name)).is_some()
}

fn tap(rt: &mut rune::Runtime<Deck>, name: &str) {
    let key = key(rt, name);
    testing::tap(rt, &key)
}

fn opened(rt: &rune::Runtime<Deck>) -> (u32, Option<String>) {
    let open = rt
        .state
        .day
        .lock()
        .unwrap()
        .opened(rt.state.layouts[0][0].id);
    (open.back, open.program)
}

#[test]
fn every_size_and_state_draws() {
    for scene in [whole, chosen, yesterday, long, empty, off, missing] {
        for (w, h) in [
            (6, 4),
            (6, 12),
            (12, 6),
            (17, 12),
            (18, 4),
            (30, 9),
            (48, 12),
        ] {
            show(|s| {
                scene(s);
                let r = &mut s.layouts[0];
                r.truncate(1);
                (r[0].w, r[0].h) = (w, h)
            });
        }
    }
}

#[test]
fn a_touch_chooses_a_program_and_a_second_one_ends_it() {
    let mut rt = show(whole);
    tap(&mut rt, "day-Blender");
    assert_eq!(opened(&rt), (0, Some("Blender".into())));
    tap(&mut rt, "day-Blender");
    assert_eq!(opened(&rt), (0, None));
}

#[test]
fn a_small_widget_opens_a_page_and_leads_back() {
    let mut rt = show(|s| with(s, Time::sample(), &[[0, 0, 11, 12]]));
    tap(&mut rt, "day-Browser");
    assert!(has(&rt, "sheet-back") && !has(&rt, "day-Blender"));
    tap(&mut rt, "sheet-back");
    assert!(has(&rt, "day-Blender"));
}

#[test]
fn the_days_before_can_be_seen() {
    let mut rt = show(whole);
    assert!(!has(&rt, "day-next"));
    tap(&mut rt, "day-previous");
    assert_eq!(opened(&rt), (1, None));
    assert!(!has(&rt, "day-previous"));
    tap(&mut rt, "day-next");
    assert_eq!(opened(&rt), (0, None));
}

#[test]
fn it_counts_only_after_somebody_turned_it_on() {
    let mut rt = show(off);
    assert!(!wanted(&rt.state));
    tap(&mut rt, "sheet-on");
    assert!(wanted(&rt.state));
    // Also while another screen is shown.
    let away = Vec::new();
    rt.state.layouts.push(away);
    rt.state.page = rt.state.layouts.len() - 1;
    assert!(wanted(&rt.state));
    rt.state.access.viewer = true;
    assert!(!wanted(&rt.state));
}

#[test]
fn who_only_watches_sees_no_times() {
    let rt = show(|s| {
        whole(s);
        s.access.viewer = true
    });
    assert!(!has(&rt, "day-Blender") && !has(&rt, "sheet-on"));
}

#[test]
fn the_editor_shows_only_made_up_times() {
    let mut s = init();
    with(&mut s, Time::empty(), &[[0, 0, 48, 12]]);
    let view = |s: &Deck, _: &mut rune::Cx<Deck>| draw(s, s.layouts[0][0], 1280., 360., true);
    let mut rt = rune::Runtime::new(s, view, (1280., 360.), rune::Env::new(true, 1.));
    rt.frame(0.);
    // Made-up times are there although none were counted, and nobody can touch them.
    assert!(has(&rt, "day") && !has(&rt, "day-Blender"));
}

#[test]
fn the_hours_fit_around_the_day() {
    let at = |hours: u32| hours * 60;
    assert_eq!(chart::hours(None, None), [at(9), at(17)]);
    let day = Some([at(9) + 20, at(16) + 50]);
    assert_eq!(chart::hours(day, Some(at(16) + 55)), [at(9), at(17)]);
    assert_eq!(chart::hours(day, Some(at(17))), [at(9), at(18)]);
    assert_eq!(chart::hours(None, Some(5)), [0, at(8)]);
    assert_eq!(chart::hours(None, Some(at(23) + 59)), [at(16), at(24)]);
}

#[test]
fn lengths_have_no_empty_parts() {
    assert_eq!(length(59), "0 min");
    assert_eq!(length(3600), "1 h");
    assert_eq!(length(6300), "1 h 45 min");
}
