//! The page Log of Preferences.
use crate::*;
use margo_log::{Level, Line};
use rune::{Env, Key, KeyEvent, Runtime};

const SIZE: (f32, f32) = (1280., 800.);

fn made(count: usize) -> Vec<Line> {
    let line = |i| Line {
        number: i as u64,
        time: chrono::Local::now(),
        level: Level::Info,
        part: "app".into(),
        text: format!("Line {i}."),
        times: 1,
    };
    (0..count).map(line).collect()
}

/// Preferences on the page Log, with this many lines.
fn log_with(count: usize) -> Runtime<Deck> {
    let mut s = init();
    s.support.made = Some(made(count));
    prefs::go(&mut s, LOG);
    let mut rt = Runtime::new(s, view, SIZE, Env::new(true, 1.));
    rt.hooks.on_key_capture = Some(shortcuts);
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<Deck>) {
    for _ in 0..90 {
        rt.frame(0.016);
    }
}

/// Types into the search of the log.
fn seek(rt: &mut Runtime<Deck>, text: &str) {
    tap(rt, "log-search");
    rt.key(KeyEvent {
        key: Key::Text(text.into()),
        mods: Default::default(),
    });
    settle(rt)
}

/// One more line at the end.
fn arrive(rt: &mut Runtime<Deck>) {
    rt.update(|s, _| {
        let count = s.support.lines().len();
        s.support.made = Some(made(count + 1));
        assert!(support::poll(s))
    });
    settle(rt)
}

/// Whether a part is inside the box with the lines.
fn in_view(rt: &Runtime<Deck>, key: &str) -> bool {
    let [_, top, _, h] = rt.presented("log-lines").unwrap().0;
    rt.presented(key)
        .is_some_and(|p| p.0[1] >= top - 1. && p.0[1] + p.0[3] <= top + h + 1.)
}

#[test]
fn the_log_follows_until_somebody_scrolls_up() {
    let mut rt = log_with(300);
    assert!(rt.find("log-newest").is_none());
    assert!(in_view(&rt, "log-line299"));
    arrive(&mut rt);
    assert!(in_view(&rt, "log-line300"));
    rt.update(|_, tx| tx.scroll_to_y("log-lines", 0.));
    settle(&mut rt);
    assert!(rt.state.support.away && !rt.state.support.follow);
    arrive(&mut rt);
    assert!(in_view(&rt, "log-line0"), "new lines do not move it");
    tap(&mut rt, "log-newest");
    settle(&mut rt);
    assert!(!rt.state.support.away && rt.find("log-newest").is_none());
    assert!(rt.state.support.follow && in_view(&rt, "log-line301"));
}

#[test]
fn problems_info_and_details_can_be_chosen() {
    let mut rt = log_with(20);
    tap(&mut rt, "log-show/segment0");
    settle(&mut rt);
    assert!(rt.find("log-empty").is_some() && rt.find("log-timeline").is_none());
    tap(&mut rt, "log-show/segment2");
    settle(&mut rt);
    assert!(rt.state.support.shown.len() == 20 && rt.find("log-empty").is_none());
}

/// A line every minute, in turn about the first two parts. Each tenth is an error.
fn varied() -> Runtime<Deck> {
    let mut lines = made(120);
    let start = chrono::Local::now();
    for (i, line) in lines.iter_mut().enumerate() {
        line.time = start + chrono::TimeDelta::minutes(i as i64);
        line.part = margo_log::PARTS[i % 2].into();
        if i % 10 == 0 {
            line.level = Level::Error;
        }
    }
    let mut rt = log_with(1);
    rt.update(|s, _| {
        s.support.made = Some(lines);
        support::poll(s);
    });
    settle(&mut rt);
    rt
}

#[test]
fn a_name_shows_only_the_lines_of_its_part() {
    let mut rt = varied();
    tap(&mut rt, "log-part1");
    settle(&mut rt);
    let log = &rt.state.support;
    assert!(log.shown.len() == 60 && log.shown.iter().all(|l| l.number % 2 == 1));
    assert!(rt.find("log-lane0").is_some(), "the other rows stay");
    tap(&mut rt, "log-all-parts");
    settle(&mut rt);
    assert_eq!(rt.state.support.shown.len(), 120);
    assert!(rt.find("log-all-parts").is_none());
}

#[test]
fn a_mark_brings_its_line_into_view() {
    let mut rt = varied();
    tap(&mut rt, "log-part1");
    tap(&mut rt, "log-span/segment2");
    settle(&mut rt);
    assert!(in_view(&rt, "log-line119"));
    // The middle of the row of another part, which is shown again.
    tap(&mut rt, "log-lane0");
    settle(&mut rt);
    let log = &rt.state.support;
    assert_eq!((log.part, log.follow), (None, false));
    let number = log.chosen.unwrap();
    assert!((56..=64).contains(&number), "{number}");
    assert!(in_view(&rt, &format!("log-line{number}")));
}

#[test]
fn resting_on_the_time_line_says_what_it_is() {
    let mut rt = varied();
    let says = |rt: &mut Runtime<Deck>, key: &str| {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_move(x, y);
        for _ in 0..120 {
            rt.frame(0.016);
        }
        rt.help_tooltip().map_or(String::new(), |t| t.0.to_owned())
    };
    let mark = says(&mut rt, "log-mark110");
    assert!(mark.ends_with(" Error: Line 110."), "{mark}");
    let part = says(&mut rt, "log-part0");
    assert_eq!(part, t!("support-part-app"));
    // The mark is still there to be pressed.
    tap(&mut rt, "log-mark80");
    assert_eq!(rt.state.support.chosen, Some(80));
}

#[test]
fn the_arrow_keys_go_along_the_lines() {
    let mut rt = varied();
    tap(&mut rt, "log-line117");
    assert_eq!(rt.state.support.chosen, Some(117));
    for (key, number) in [(Key::Up, 116), (Key::Down, 117), (Key::Down, 118)] {
        rt.key(KeyEvent {
            key,
            mods: Default::default(),
        });
        settle(&mut rt);
        assert_eq!(rt.state.support.chosen, Some(number));
    }
}

#[test]
fn the_time_line_folds() {
    let mut rt = varied();
    let high = |rt: &Runtime<Deck>| rt.presented("log-timeline").unwrap().0[3];
    let open = high(&rt);
    tap(&mut rt, "log-fold");
    settle(&mut rt);
    assert!(
        rt.state.support.page.folded && high(&rt) < 60.,
        "{}",
        high(&rt)
    );
    let drawn = (0..60).filter(|_| rt.frame(1. / 60.)).count();
    assert_eq!(drawn, 0);
    rt.update(|s, _| prefs::go(s, PREFS));
    rt.update(|s, _| prefs::go(s, LOG));
    settle(&mut rt);
    assert!(high(&rt) < 60., "it stays so on the way back");
    tap(&mut rt, "log-fold");
    settle(&mut rt);
    assert_eq!(high(&rt), open);
}

#[test]
fn the_page_stays_as_it_was_left_after_a_restart() {
    let folder = std::env::temp_dir().join(format!("margo-log-{}", layout::fresh_id()));
    std::fs::create_dir(&folder).unwrap();
    profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
    assert_eq!(support::load().page, support::Page::default());
    support::arrange(&mut init(), |page| {
        page.folded = true;
        page.tall = Some(99.);
    });
    let page = support::load().page;
    assert!(page.folded && !page.lines_folded && page.tall == Some(99.));
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_lines_fold_and_open_for_what_is_looked_for() {
    let mut rt = varied();
    let foot = |rt: &Runtime<Deck>| rt.presented("log-report").unwrap().0[1];
    let before = foot(&rt);
    let folded = |rt: &mut Runtime<Deck>| {
        tap(rt, "log-lines-fold");
        settle(rt);
        assert!(rt.find("log-lines").is_none() && rt.find("log-box").is_some());
    };
    folded(&mut rt);
    assert_eq!(foot(&rt), before, "what stands below does not move");
    tap(&mut rt, "log-mark110");
    settle(&mut rt);
    assert!(in_view(&rt, "log-line110"));
    folded(&mut rt);
    seek(&mut rt, "Line");
    assert!(rt.find("log-lines").is_some());
}

#[test]
fn a_selected_line_can_be_let_go() {
    let mut rt = varied();
    assert!(rt.find("log-selected").is_none());
    for (open, close) in [
        ("log-line117", "log-line117"),
        ("log-line117", "log-deselect"),
        ("log-mark110", "log-mark110"),
    ] {
        tap(&mut rt, open);
        settle(&mut rt);
        assert!(rt.find("log-selected").is_some(), "{open}");
        tap(&mut rt, close);
        settle(&mut rt);
        assert!(rt.find("log-selected").is_none(), "{close}");
    }
    tap(&mut rt, "log-line109");
    settle(&mut rt);
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Default::default(),
    });
    settle(&mut rt);
    assert!(rt.find("log-selected").is_none() && rt.state.panel == LOG);
}

#[test]
fn the_time_line_can_be_made_taller_and_shorter() {
    let mut rt = varied();
    let high = |rt: &Runtime<Deck>| rt.presented("log-lanes").unwrap().0[3];
    let own = high(&rt);
    let mut drag = |by: f32| {
        let (x, y) = rt.find("log-resize").unwrap();
        rt.pointer_down(x, y);
        for step in 1..=4 {
            rt.pointer_move(x, y + by * step as f32 / 4.);
            rt.frame(0.016);
        }
        rt.pointer_up(x, y + by);
        settle(&mut rt);
        high(&rt)
    };
    assert!((drag(30.) - own - 30.).abs() < 1., "it follows the pointer");
    let most = drag(2000.);
    assert!(most > own + 30.);
    assert_eq!(drag(-2000.), own, "two rows are never cut");
    assert!(drag(20.) > own);
    for _ in 0..2 {
        tap(&mut rt, "log-resize");
    }
    settle(&mut rt);
    assert_eq!((high(&rt), rt.state.support.page.tall), (own, None));
}

#[test]
fn a_line_can_be_copied() {
    let mut rt = varied();
    tap(&mut rt, "log-line117");
    settle(&mut rt);
    let width = rt.presented("log-copy-line").unwrap().0[2];
    tap(&mut rt, "log-copy-line");
    let [start, middle, end] = green(&mut rt);
    assert!(
        start <= middle && middle <= end && end == 1.,
        "{start} {middle} {end}"
    );
    let told = rt.state.support.copied.as_mut().unwrap();
    assert_eq!((told.what, told.rows), (support::What::Line(117), 1));
    told.at = Instant::now().checked_sub(support::COPIED).unwrap();
    assert!(support::poll(&mut rt.state));
    rt.invalidate();
    rt.frame(0.016);
    let [start, middle, end] = green(&mut rt);
    assert!(
        start >= middle && middle >= end && end == 0.,
        "{start} {middle} {end}"
    );
    assert_eq!(rt.presented("log-copy-line").unwrap().0[2], width);
}

/// How clear the green is at once, on the way and in the end. A busy computer may already be
/// further.
fn green(rt: &mut Runtime<Deck>) -> [f32; 3] {
    [0, 60, 400].map(|wait| {
        std::thread::sleep(Duration::from_millis(wait));
        // Tests do not move by themselves.
        themes::motion::BEATS[0].go();
        settle(rt);
        rt.presented("log-copied").map_or(-1., |p| p.1)
    })
}

#[test]
fn a_closed_log_does_no_work() {
    let mut s = init();
    margo_log::info("app", "One more");
    assert!(!support::poll(&mut s));
    assert!(s.support.shown.is_empty());
    prefs::go(&mut s, LOG);
    assert!(s.support.shown.iter().any(|l| l.text == "One more"));
    prefs::go(&mut s, PREFS);
    assert!(s.support.shown.is_empty());
}

#[test]
fn an_open_log_at_rest_draws_nothing() {
    let mut rt = log_with(4000);
    let drawn = (0..120).filter(|_| rt.frame(1. / 60.)).count();
    assert_eq!(drawn, 0);
}

#[test]
fn only_lines_in_view_are_built() {
    let rt = log_with(4000);
    let parts = rt.elements().into_iter().filter_map(|e| e.key);
    let count = parts.filter(|k| k.starts_with("log-line")).count();
    assert!((10..120).contains(&count), "{count}");
}

#[test]
fn a_match_is_brought_into_view() {
    let mut rt = log_with(300);
    seek(&mut rt, "Line 7.");
    tap(&mut rt, "log-mode/segment1");
    settle(&mut rt);
    assert_eq!(rt.state.support.hits, [7]);
    assert!(!in_view(&rt, "log-line7"));
    tap(&mut rt, "log-after");
    settle(&mut rt);
    assert!(in_view(&rt, "log-line7") && !rt.state.support.follow);
    tap(&mut rt, "log-newest");
    settle(&mut rt);
    assert!(rt.state.support.follow);
    tap(&mut rt, "log-before");
    settle(&mut rt);
    assert!(in_view(&rt, "log-line7"));
}

#[test]
fn a_half_typed_expression_keeps_the_lines() {
    let mut rt = log_with(300);
    assert!(rt.find("log-regex").is_none(), "only while searching");
    rt.state.support.regex = true;
    seek(&mut rt, "(");
    assert!(rt.find("log-wrong").is_some());
    assert!(in_view(&rt, "log-line299"));
    seek(&mut rt, "9)");
    assert!(rt.find("log-wrong").is_none());
    assert!(rt.state.support.shown.iter().all(|l| l.text.contains('9')));
}

#[test]
fn copying_says_so_for_a_moment() {
    let mut rt = log_with(20);
    tap(&mut rt, "log-copy");
    let mut told = rt.state.support.copied.unwrap();
    assert_eq!((told.what, told.rows), (support::What::Log, 20));
    told.at = Instant::now().checked_sub(support::COPIED).unwrap();
    rt.state.support.copied = Some(told);
    assert!(support::poll(&mut rt.state));
    assert!(rt.state.support.copied.is_none());
}

#[test]
fn the_list_of_pages_scrolls_in_the_smallest_window() {
    let mut s = init();
    prefs::open(&mut s);
    let mut rt = Runtime::new(s, view, window_memory::LEAST, Env::new(true, 1.));
    rt.frame(0.);
    reach(&mut rt, "prefs-log");
    assert_eq!(rt.state.panel, LOG);
}

#[test]
fn problems_are_counted_beside_the_page() {
    let mut s = init();
    prefs::open(&mut s);
    let mut rt = Runtime::new(s, view, SIZE, Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.find("prefs-problems").is_none());
    rt.state.ytm.playback_error = "Track unavailable".into();
    rt.invalidate();
    settle(&mut rt);
    assert!(rt.find("prefs-problems").is_some());
    reach(&mut rt, "prefs-log");
    assert!(rt.find("log-problem-music").is_some());
}

#[test]
fn a_small_window_keeps_its_zoom() {
    let mut rt = log_with(300);
    for size in [(900., 600.), window_memory::LEAST, SIZE, (700., 500.)] {
        rt.set_viewport(size, 2.);
        for _ in 0..4 {
            rt.invalidate();
            rt.frame(0.016);
            assert_eq!(
                rt.state.zoom.get(),
                window_memory::zoom(size, 1.),
                "{size:?}"
            );
        }
    }
}

#[test]
fn report_copies_the_log_and_can_return_to_it() {
    let mut rt = log_with(20);
    reach(&mut rt, "log-report");
    assert!(rt.state.support.report);
    reach(&mut rt, "report-copy");
    assert_eq!(rt.state.support.copied.map(|told| told.rows), Some(20));
    reach(&mut rt, "report-read");
    assert!(!rt.state.support.report);
    assert_eq!(rt.state.panel, LOG);
}

#[test]
fn about_can_open_the_report() {
    let mut rt = log_with(8);
    reach(&mut rt, "prefs-about");
    assert_eq!(rt.state.panel, ABOUT);
    reach(&mut rt, "about-copy");
    assert_eq!(rt.state.status.text, t!("support-copied"));
    reach(&mut rt, "about-report");
    assert!(rt.state.support.report);
}

#[test]
fn issue_template_keeps_the_prefill_ids() {
    let form = include_str!("../../.github/ISSUE_TEMPLATE/bug.yml");
    assert!(form.contains("id: computer") && form.contains("id: errors"));
}

#[test]
fn the_report_can_be_read_and_copied_in_a_small_window() {
    for tag in ["en-US", "da-DK"] {
        language::choose(tag);
        for light in [false, true] {
            let mut s = init();
            s.options.colors = u8::from(light);
            s.support.made = Some(made(3));
            s.support.report = true;
            prefs::go(&mut s, LOG);
            let mut rt = Runtime::new(s, view, (640., 420.), Env::new(!light, 1.));
            settle(&mut rt);
            reach(&mut rt, "report-copy");
            assert_eq!(rt.state.support.copied.map(|told| told.rows), Some(3));
            reach(&mut rt, "report-read");
            assert!(!rt.state.support.report);
            rt.update(|s, _| s.support.report = true);
            settle(&mut rt);
            tap(&mut rt, "report-close");
            assert!(!rt.state.support.report);
        }
    }
}

#[test]
fn switches_slide_like_everywhere_else() {
    let mut rt = log_with(20);
    seek(&mut rt, "Line");
    for (page, key, name) in [
        (LOG, "log-regex", t!("profiles-regex")),
        (UPDATES, "update-auto", t!("updates-auto")),
    ] {
        rt.update(move |s, _| prefs::go(s, page));
        settle(&mut rt);
        *flair::KNOBS.lock().unwrap() = None;
        tap(&mut rt, key);
        let knobs = flair::KNOBS.lock().unwrap();
        assert!(
            knobs.as_ref().is_some_and(|k| k.contains_key(name)),
            "{key}"
        );
    }
}
