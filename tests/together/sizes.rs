//! Checks that everything has its place on the screens people have, from 720p to 4K, with the
//! usual scaling of the system.
use crate::*;
use rune::{Env, Runtime};

const SCREENS: [(u32, u32); 7] = [
    (1280, 720),
    (1366, 768),
    (1920, 1080),
    (1920, 1200),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];
const SCALES: [f32; 7] = [1., 1.25, 1.5, 1.75, 2., 2.5, 3.];

/// Every screen with every scaling, in points. A system offers no scaling that leaves less.
fn all() -> impl Iterator<Item = (String, f32, f32, f32)> {
    SCREENS
        .into_iter()
        .flat_map(|(w, h)| {
            SCALES.map(|k| (format!("{w} × {h} at {k}"), w as f32 / k, h as f32 / k, k))
        })
        .filter(|s| s.1 >= 640. && s.2 >= 468.)
}

/// The parts that can be used and do not fit: outside of the window, or over each other.
/// `pages` leaves out the screens on both sides, which wait there for a swipe.
fn faults(rt: &Runtime<Deck>, w: f32, h: f32, scrolls: bool, pages: bool) -> Vec<String> {
    let zoom = rt.state.zoom.get();
    let (w, h) = (w / zoom, h / zoom);
    let all = rt.elements();
    // Of a list that scrolls, only what is in view counts. The rest can be reached.
    let listed = |e: &rune::ElementInfo| {
        let up = |e: &rune::ElementInfo| e.parent.and_then(|i| all.get(i));
        std::iter::successors(up(e), |e| up(e)).any(|e| e.scroll_axes[1])
    };
    let parts: Vec<_> = all
        .iter()
        .filter(|e| e.focusable && !e.exiting && !e.inert && e.opacity > 0. && e.rect[2] > 1.)
        .map(|e| {
            let name = e.key.as_ref().or(e.label.as_ref()).or(e.text.as_ref());
            let rect = if listed(e) { e.visible } else { e.rect };
            (name.unwrap_or(&e.path).clone(), rect)
        })
        .filter(|(_, r)| r[2] > 1. && r[3] > 1.)
        .filter(|(_, r)| !pages || r[0] < w - 1. && r[0] + r[2] > 1.)
        .collect();
    let mut bad = Vec::new();
    for (i, (name, a)) in parts.iter().enumerate() {
        let inside = a[0] > -1.5
            && a[0] + a[2] < w + 1.5
            && (scrolls || a[1] > -1.5 && a[1] + a[3] < h + 1.5);
        if !inside {
            bad.push(format!("{name} is outside: {a:?}"))
        }
        for (other, b) in &parts[i + 1..] {
            let x = (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]);
            let y = (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]);
            let small = (a[2] * a[3]).min(b[2] * b[3]);
            // A button may sit on a larger one.
            if x > 2. && y > 2. && x * y < small * 0.96 && !scrolls {
                bad.push(format!("{name} and {other} overlap: {a:?} {b:?}"))
            }
        }
    }
    bad
}

/// Looks for faults in every language at the same time, as some have longer words.
fn check(look: fn() -> Vec<String>) {
    let all: Vec<_> = std::thread::scope(|scope| {
        let runs = language::all().into_iter().map(|(tag, _)| {
            scope.spawn(move || {
                language::choose(tag);
                let faults = look().into_iter();
                faults.map(|f| format!("{tag}, {f}")).collect::<Vec<_>>()
            })
        });
        let runs: Vec<_> = runs.collect();
        runs.into_iter()
            .flat_map(|r| r.join().expect("a window that can be drawn"))
            .collect()
    });
    assert!(all.is_empty(), "{} faults:\n{}", all.len(), all.join("\n"))
}

#[test]
fn the_main_window_fits_every_screen() {
    check(main_window)
}

#[test]
fn preferences_fit_every_screen() {
    check(preferences)
}

#[test]
fn the_display_fits_every_screen() {
    check(display)
}

fn main_window() -> Vec<String> {
    let mut bad = Vec::new();
    for (name, w, h, k) in all() {
        // Maximized over a taskbar, and as it opens the first time.
        let (w, h) = (w, h - 48.);
        let area = ((w * k) as u32, (h * k) as u32);
        for (w, h) in [(w, h), window_memory::fitted((1280., 800.), area, k as f64)] {
            let mut s = init();
            s.layouts = vec![vec![layout::placed(tasks::LIST, 0, 0, 24, 10)]; 3];
            layout::select(&mut s, 0);
            let mut rt = Runtime::new(s, view, (w, h), Env::new(true, k));
            rt.frame(0.);
            let zoom = rt.state.zoom.get();
            // Text gets no smaller than on a screen without scaling.
            assert!(zoom * k > 0.97, "{name}: {zoom}");
            let (left, right) = stage::columns();
            let middle = left..=w / zoom - right;
            for key in ["toggle", "open-displays", "library"] {
                let x = rt.find(key).unwrap_or_else(|| panic!("{name}: {key}")).0;
                if !middle.contains(&x) {
                    bad.push(format!("{name}: {key} is not in the middle"))
                }
            }
            let mut faults = faults(&rt, w, h, false, false);
            // The widgets under the screen scroll, but some of them are always in view.
            let card = |f: &str| f.contains("shelf") && !f.contains("shelf-");
            faults.retain(|f| !card(f));
            let mut cards = rt
                .elements()
                .into_iter()
                .filter(|e| e.key.as_deref().is_some_and(card) && e.rect[1] + 60. < h / zoom);
            if cards.next().is_none() {
                bad.push(format!("{name}: no widget is in view"))
            }
            bad.extend(faults.into_iter().map(|f| format!("{name}: {f}")))
        }
    }
    bad
}

fn preferences() -> Vec<String> {
    let mut bad = Vec::new();
    for (name, w, h, k) in all() {
        for panel in [PREFS, 0] {
            let mut s = init();
            s.panel = panel;
            let mut rt = Runtime::new(s, view, (w, h - 48.), Env::new(true, k));
            rt.frame(0.);
            rt.frame(1.);
            let faults = faults(&rt, w, h - 48., true, false);
            bad.extend(faults.into_iter().map(|f| format!("{name}: {f}")))
        }
    }
    bad
}

fn display() -> Vec<String> {
    type Scene = (&'static str, fn(&mut Deck), bool);
    let scenes: [Scene; 10] = [
        ("gaming", |s| guide::ready_scene(s, 0), false),
        ("work", |s| guide::ready_scene(s, 1), false),
        ("music", |s| guide::ready_scene(s, 2), false),
        ("tasks", |s| tasks::scene(s, 0), false),
        ("blocks", |s| tasks::scene(s, 3), false),
        ("timer", timers::ringing_scene, true),
        ("meeting", calendar::alert_scene, true),
        ("needs", previews::needs_scene, true),
        ("player", ytm::scene, true),
        ("voice", voice::screen_scene, true),
    ];
    let more = [
        (2560., 720.),
        (1920., 480.),
        (1024., 768.),
        (720., 1280.),
        (720., 2560.),
    ]
    .map(|(w, h)| (format!("{w} × {h}"), w, h, 1.));
    let sizes: Vec<_> = all().chain(more).collect();
    let tag = language::current();
    std::thread::scope(|scope| {
        let runs: Vec<_> = scenes
            .into_iter()
            .map(|(scene, make, scrolls)| {
                let sizes = &sizes;
                scope.spawn(move || {
                    language::choose(tag);
                    let mut bad = Vec::new();
                    for (name, w, h, k) in sizes {
                        let mut s = init();
                        make(&mut s);
                        layout::turn_all(&mut s, h > w);
                        let mut rt = Runtime::new(s, overlay, (*w, *h), Env::new(true, *k));
                        rt.frame(0.);
                        rt.frame(1.);
                        let faults = faults(&rt, *w, *h, scrolls, true);
                        bad.extend(faults.iter().map(|f| format!("{name}, {scene}: {f}")))
                    }
                    bad
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|r| r.join().expect("a scene that can be drawn"))
            .collect()
    })
}

#[test]
fn windows_open_inside_the_screen() {
    use window_memory::{fitted, zoom};

    assert_eq!(fitted((1280., 800.), (3840, 2088), 1.5), (1280., 800.));
    assert_eq!(fitted((1280., 800.), (1280, 672), 1.25), (1024., 537.6));
    assert_eq!(zoom((1280., 800.), 1.), 1.);
    // The size is told at the zoom of before, and the answer stays the same.
    let first = zoom((1024., 528.), 1.);
    assert_eq!(first, 0.8);
    assert_eq!(zoom((1024. / first, 528. / first), first), first);
}
