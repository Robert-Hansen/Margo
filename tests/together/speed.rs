//! Checks that Margo stays light: a screen at rest draws nothing, and a new picture is ready
//! long before the display wants it. Run alone, so that nothing else takes the processor:
//! `cargo test --locked speed -- --ignored --test-threads=1 --nocapture`
use crate::*;
use margo_app::themes::motion::{BEATS, Place};
use rune::{Env, Runtime};

const SIZE: (f32, f32) = (2560., 720.);
/// Time for one picture at 60 a second is 16.7 ms. The rest is for the graphics card.
const MOST: f64 = 5.;

fn scene(theme: Option<themes::Theme>, make: impl Fn(&mut Deck), still: bool) -> Runtime<Deck> {
    let mut s = init();
    make(&mut s);
    s.chart_settings.still = still;
    match theme {
        Some(theme) => s.looks.insert(s.names[s.page], theme),
        None => s.looks.remove(&s.names[s.page]),
    };
    assert_eq!(themes::of(&s, s.page), theme);
    Runtime::new(s, overlay, SIZE, Env::new(true, 1.))
}

fn looks() -> impl Iterator<Item = Option<themes::Theme>> {
    testing::every_theme().map(Some).chain([None])
}

#[test]
fn a_screen_at_rest_draws_nothing() {
    for theme in looks() {
        for (name, make) in [
            ("gaming", (|s| guide::ready_scene(s, 0)) as fn(&mut Deck)),
            ("tasks", |s| tasks::scene(s, 0)),
        ] {
            let mut rt = scene(theme, make, true);
            // Everything finds its place first.
            for _ in 0..240 {
                rt.frame(1. / 60.);
            }
            let drawn = (0..120).filter(|_| rt.frame(1. / 60.)).count();
            assert_eq!(drawn, 0, "{}, {name}", themes::title(theme));
            if name == "tasks" {
                continue;
            }
            // And it does notice when there is something new.
            rt.state.history[23] = 77.;
            rt.invalidate();
            assert!(rt.frame(1. / 60.), "{}, {name}", themes::title(theme));
        }
    }
}

/// Where everything lies that was painted.
fn look(rt: &Runtime<Deck>) -> Vec<([f32; 4], [f32; 4])> {
    rt.instances().iter().map(|i| (i.rect, i.uv)).collect()
}

#[test]
fn a_screensaver_rests_with_static() {
    for saver in strip::Saver::ALL {
        for still in [true, false] {
            let mut rt = scene(None, |s| strip::saver_scene(s, saver), still);
            for _ in 0..60 {
                rt.frame(1. / 60.);
            }
            let mut last = look(&rt);
            let drawn = (0..20)
                .filter(|_| {
                    std::thread::sleep(Duration::from_millis(5));
                    BEATS[Place::Display as usize].go();
                    rt.frame(1. / 60.);
                    // Frames do not tell about layers that are drawn again by themselves.
                    let now = look(&rt);
                    let changed = now != last;
                    last = now;
                    changed
                })
                .count();
            assert_eq!(drawn > 0, !still, "{saver:?}: {drawn}");
        }
    }
}

#[test]
#[ignore = "measures time, so it runs alone"]
fn a_screensaver_is_ready_in_time() {
    let mut slow = Vec::new();
    for saver in strip::Saver::ALL {
        let mut rt = scene(None, |s| strip::saver_scene(s, saver), false);
        let mut shapes = 0;
        let mut times: Vec<f64> = (0..200)
            .map(|_| {
                BEATS[Place::Display as usize].go();
                BEATS[Place::Display as usize].slow.bump();
                let start = Instant::now();
                rt.frame(1. / 60.);
                let time = start.elapsed().as_secs_f64() * 1000.;
                shapes = rt.instances().len();
                time
            })
            .collect();
        // The first one also builds what stays the same.
        let first = times.remove(0);
        times.sort_by(f64::total_cmp);
        let (middle, late) = (times[100], times[190]);
        println!(
            "{saver:<12?} {middle:>6.2} ms, slowest {late:>6.2} ms, first {first:>6.1} ms, {shapes} shapes"
        );
        if middle > MOST {
            slow.push(format!("{saver:?}: {middle:.1} ms"))
        }
    }
    assert!(slow.is_empty(), "over {MOST} ms: {}", slow.join(", "))
}

#[test]
#[ignore = "measures time, so it runs alone"]
fn a_picture_is_ready_in_time() {
    let mut slow = Vec::new();
    for theme in looks() {
        let mut rt = scene(theme, |s| guide::ready_scene(s, 0), false);
        for _ in 0..30 {
            rt.frame(1. / 60.);
        }
        let mut times: Vec<f64> = (0..90)
            .map(|i| {
                rt.state.history[23] = i as f32;
                rt.invalidate();
                let start = Instant::now();
                rt.frame(1. / 60.);
                start.elapsed().as_secs_f64() * 1000.
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let (middle, late) = (times[45], times[85]);
        let name = themes::title(theme);
        println!("{name:<18} {middle:>6.2} ms, slowest {late:>6.2} ms");
        if middle > MOST {
            slow.push(format!("{name}: {middle:.1} ms"))
        }
    }
    assert!(slow.is_empty(), "over {MOST} ms: {}", slow.join(", "))
}
