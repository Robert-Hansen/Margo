//! Comfort on the touch display: dimming while nobody is around, and the dots that show
//! which screen is open.
pub use margo_ui_settings::strip::*;

use super::*;

/// Time since the last key, mouse or touch input anywhere.
#[cfg(windows)]
pub fn idle() -> Duration {
    use windows::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };

    if cfg!(any(test, feature = "testing")) {
        return Duration::ZERO;
    }
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `info` is alive and knows its size.
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return Duration::ZERO;
    }
    // SAFETY: It takes nothing and only answers a number.
    Duration::from_millis(unsafe { GetTickCount() }.wrapping_sub(info.dwTime) as u64)
}

/// Asking takes a small program on some systems, so it happens away from the interface.
/// While nobody is there it asks more often, to wake the display soon.
#[cfg(not(windows))]
pub fn idle() -> Duration {
    use std::sync::Mutex;

    struct Last {
        at: Option<Instant>,
        idle: Duration,
        busy: bool,
    }

    static LAST: Mutex<Last> = Mutex::new(Last {
        at: None,
        idle: Duration::ZERO,
        busy: false,
    });
    if cfg!(any(test, feature = "testing")) {
        return Duration::ZERO;
    }
    let mut last = LAST.lock().unwrap();
    let wait = if last.idle > Duration::from_secs(50) {
        1
    } else {
        15
    };
    if !last.busy && last.at.is_none_or(|at| at.elapsed().as_secs() >= wait) {
        last.busy = true;
        std::thread::spawn(|| {
            let idle = crate::unix::idle().unwrap_or_default();
            let mut last = LAST.lock().unwrap();
            last.idle = idle;
            last.at = Some(Instant::now());
            last.busy = false
        });
    }
    last.idle
}

/// Look once a second, on the controller.
pub fn watch(s: &mut Deck) {
    // A ringing timer, a meeting, rain, cheap power, somebody at the door and an agent that asks must be seen.
    s.strip.dim = (s.strip.forced || s.strip.tried() || s.strip.minutes > 0 && s.strip.due(idle()))
        && !timers::ringing(s)
        && calendar::alert(s).is_none()
        && !rain::waits(s)
        && !power::waits(s)
        && !unifi::waits(s)
        && !agents::waits(s)
}

/// Covers the display while it is dimmed. The first touch only wakes it.
pub fn shade(s: &Deck, w: f32, h: f32) -> Option<El> {
    if !s.strip.dim {
        return None;
    }
    let mut cover = el()
        .key("strip-shade")
        .absolute(0., 0.)
        .size(w, h)
        .fill(ink(0.).alpha(if s.strip.still() { 1. } else { 0.8 }))
        .label(t!("window-wake"))
        .transition(rune::Transition::opacity())
        .on_press(|s: &mut Deck, tx: &mut Tx| {
            s.strip.dim = false;
            if (s.strip.forced || s.strip.tried())
                && let Some(c) = &s.controller
            {
                c.update(|d, _| (d.strip.forced, d.strip.trying) = (false, None))
            }
            (s.strip.forced, s.strip.trying) = (false, None);
            tx.animated()
        });
    if let Some(saver) = s.strip.saver {
        let moves = (!s.chart_settings.still).then_some(themes::motion::Place::Display);
        cover = cover.child(strip::picture(s, saver, moves, w, h))
    } else if s.strip.clock {
        // Moves every minute, so no part of the display shows the same thing for hours.
        let minute = Local::now().timestamp() / 60;
        let (x, y) = ((minute * 7 % 11) as f32 / 10., (minute * 3 % 5) as f32 / 4.);
        let (cw, ch) = (w * 0.24, h * 0.5);
        cover = cover.child(
            el().absolute((w - cw) * x, (h - ch) * y)
                .size(cw, ch)
                .center()
                .opacity(0.42)
                .child(dashboard::face(s, 0, cw, ch, false)),
        )
    }
    Some(cover)
}

pub fn dots_scene(s: &mut Deck) {
    s.swipe.dots.place.snap([0., 0.]);
}

pub fn clock_scene(s: &mut Deck) {
    s.strip.dim = true
}

/// The display while it shows `saver`.
pub fn saver_scene(s: &mut Deck, saver: Saver) {
    s.strip.dim = true;
    s.strip.saver = Some(saver)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::TouchPhase::*;

    #[test]
    fn the_touch_that_wakes_answers_no_agent() {
        let mut s = init();
        agents::busy(&mut s);
        s.strip.dim = true;
        let key = format!("agents-allow-{}", s.layouts[0][0].id);
        let asks = |rt: &rune::Runtime<Deck>| rt.state.agents.lock().unwrap().asks.len();
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        std::thread::sleep(agents::CALM);
        let (x, y) = rt.find(&key).unwrap();
        // The first touch wakes, the second comes too soon, and only the third is meant.
        for left in [1, 1, 0] {
            if left == 0 {
                std::thread::sleep(agents::CALM)
            }
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            for _ in 0..40 {
                rt.frame(0.016);
            }
            assert!(!rt.state.strip.dim);
            assert_eq!(asks(&rt), left);
        }
    }

    #[test]
    fn first_touch_only_wakes() {
        let mut s = init();
        layout::folder_scene(&mut s);
        let folder = s.layouts[0][0].id;
        s.strip.dim = true;
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        let (x, y) = rt.find(&format!("folder-{folder}")).unwrap();
        for wake in [true, false] {
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            for _ in 0..40 {
                rt.frame(0.016);
            }
            assert!(!rt.state.strip.dim);
            assert_eq!(rt.state.folder.open.is_none(), wake);
        }
    }

    #[test]
    fn a_touch_ends_a_screensaver_that_is_tried() {
        let mut s = init();
        s.strip.saver = Some(Saver::Cat);
        s.strip.trying = Some(Instant::now());
        watch(&mut s);
        assert!(s.strip.still());
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        let (x, y) = rt.find("strip-shade").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        watch(&mut rt.state);
        assert!(!rt.state.strip.dim && !rt.state.strip.tried());
        // The choice stays.
        assert_eq!(rt.state.strip.saver, Some(Saver::Cat));
    }

    #[test]
    fn swiping_shows_the_dots() {
        let mut rt = rune::Runtime::new(init(), overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        assert!(!rt.state.swipe.dots.shown());
        rt.touch(1, Started, 1200., 700., 0.);
        rt.touch(1, Moved, 700., 700., 0.09);
        rt.frame(0.016);
        assert!(rt.state.swipe.dots.shown());
        rt.touch(1, Ended, 600., 700., 0.11);
        rt.frame(0.016);
        assert_eq!(rt.state.page, 1);
    }
}
