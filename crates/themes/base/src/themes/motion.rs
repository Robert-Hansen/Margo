//! What moves in a theme. A moving layer is drawn again by itself, as often as the monitor shows a
//! picture, while the widgets around it stay as they are. Nothing runs while no moving theme is on
//! screen.
use super::*;
use rune::{Live, LiveRev, canvas_with_live};
use std::sync::{
    LazyLock, Mutex,
    atomic::{AtomicBool, AtomicU32, Ordering},
    mpsc,
};
use std::time::Duration;

/// Which of the two windows a layer is in: this one, or the display.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Window = 0,
    Display = 1,
}

pub struct Beat {
    pub rev: LiveRev,
    /// For what is so slow that nobody sees whether it is drawn for every picture.
    pub slow: LiveRev,
    pub slowed: Mutex<Option<Instant>>,
    /// For charts on their way to a new value, and whether one asked for the next picture.
    pub glides: LiveRev,
    pub gliding: AtomicBool,
    pub time: Live<f32>,
    pub place: Place,
}

pub static START: LazyLock<Instant> = LazyLock::new(Instant::now);
pub static BEATS: LazyLock<[Beat; 2]> = LazyLock::new(|| {
    [Place::Window, Place::Display].map(|place| Beat {
        rev: LiveRev::new(),
        slow: LiveRev::new(),
        slowed: Mutex::new(None),
        glides: LiveRev::new(),
        gliding: AtomicBool::new(false),
        time: Live::new(0.),
        place,
    })
});
thread_local! {
    pub static PLACE: Cell<Option<Place>> = const { Cell::new(None) };
    pub static CALM: Cell<bool> = const { Cell::new(false) };
    pub static HERE: Cell<Place> = const { Cell::new(Place::Window) };
}

/// Seconds since the start.
pub fn seconds() -> f64 {
    moment().unwrap_or_else(|| START.elapsed().as_secs_f64())
}

/// The moment that a picture for a check shows.
pub fn moment() -> Option<f64> {
    if cfg!(debug_assertions) {
        std::env::var("MARGO_MOMENT").ok()?.parse().ok()
    } else {
        None
    }
}

/// Pictures per second: those of the monitor that the display is on, or fewer if someone chose so.
pub static RATE: AtomicU32 = AtomicU32::new(60);

pub fn set_rate(hertz: u32) {
    RATE.store(hertz.clamp(10, 500), Ordering::Relaxed)
}

/// The time between two pictures on the display.
pub fn step() -> Duration {
    Duration::from_secs_f64(1. / RATE.load(Ordering::Relaxed) as f64)
}

/// When the display last took a step.
pub static BEAT: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether something keeps the display going, so that other things can move along.
pub fn beating() -> bool {
    BEAT.lock()
        .unwrap()
        .is_some_and(|t| t.elapsed() < step() * 2)
}

impl Beat {
    /// Ask for the next picture. Nothing asks while the window is hidden, so a hidden theme stops
    /// by itself.
    pub fn next(&self) {
        // Pictures for a file and tests stand still.
        static STILL: LazyLock<bool> = LazyLock::new(|| {
            cfg!(any(test, feature = "testing")) || std::env::args().any(|a| a == "--snap")
        });
        // The preview rests while another program is in use.
        if !*STILL && (self.place == Place::Display || platform::in_front()) {
            if self.place == Place::Window {
                self.go();
                return;
            }
            // With monitors of different rates Windows would draw at the fastest one.
            static ALARM: LazyLock<mpsc::SyncSender<()>> = LazyLock::new(|| {
                let (send, wanted) = mpsc::sync_channel::<()>(1);
                std::thread::Builder::new()
                    .name("themes".into())
                    .spawn(move || {
                        while wanted.recv().is_ok() {
                            let mut due = Instant::now();
                            let mut asked = due;
                            // Steps come by themselves for as long as pictures are drawn, so one
                            // late picture does not hold up the ones after it.
                            while asked.elapsed() < Duration::from_millis(250) {
                                due = (due + step()).max(Instant::now());
                                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                                *BEAT.lock().unwrap() = Some(Instant::now());
                                while wanted.try_recv().is_ok() {
                                    asked = Instant::now()
                                }
                                BEATS[Place::Display as usize].go();
                            }
                        }
                    })
                    .expect("a thread for the themes");
                send
            });
            // All layers of a picture ask. One is enough.
            let _ = ALARM.try_send(());
        }
    }
}

/// A line of text that slides: where it is, and how clear its start and its end are.
#[derive(Clone)]
pub struct Slide {
    pub place: Live<[f32; 2]>,
    pub start: Live<f32>,
    pub end: Live<f32>,
}

pub struct Kept {
    pub key: u64,
    pub slide: Slide,
    pub path: Box<dyn Fn(f32) -> [f32; 4] + Send>,
    pub began: f64,
    pub seen: Instant,
}

/// The lines that slide in each window.
pub static SLIDES: [Mutex<Vec<Kept>>; 2] = [const { Mutex::new(Vec::new()) }; 2];

impl Kept {
    pub fn go(&self) {
        let [x, y, start, end] = (self.path)((seconds() - self.began) as f32);
        self.slide.place.set([x, y]);
        self.slide.start.set(start);
        self.slide.end.set(end);
    }
}

impl Beat {
    /// Asks for the next picture of a chart. Charts that have arrived are not drawn along.
    pub fn glide(&self) {
        self.gliding.store(true, Ordering::Relaxed);
        self.next()
    }

    /// Everything that moves in this window takes one step.
    pub fn go(&self) {
        self.time.set(seconds() as f32);
        for kept in SLIDES[self.place as usize].lock().unwrap().iter() {
            kept.go()
        }
        self.rev.bump();
        if self.gliding.swap(false, Ordering::Relaxed) {
            self.glides.bump();
        }
        let mut last = self.slowed.lock().unwrap();
        if last.is_none_or(|t| t.elapsed() >= SLOW) {
            *last = Some(Instant::now());
            self.slow.bump();
        }
    }
}

/// The least time between two drawings of a [`slow_layer`]. A little less than a thirtieth of a
/// second, so that it is every second picture of 60.
const SLOW: Duration = Duration::from_millis(30);

/// The window that is being built, and whether motion is turned off.
pub fn enter(place: Place, still: bool) {
    HERE.set(place);
    CALM.set(still)
}

pub fn here() -> usize {
    HERE.get() as usize
}

/// Whether short motions play here.
pub fn lively() -> bool {
    !CALM.get() && !super::REST.get()
}

/// A drawing over its parent that is drawn again for as long as it says so.
pub fn brief(draw: impl Fn([f32; 2], Shape) -> (Shape, bool) + 'static) -> El {
    under(el(), draw).absolute(0., 0.).w_full().h_full()
}

/// The same, under what is inside `el`.
pub fn under(el: El, draw: impl Fn([f32; 2], Shape) -> (Shape, bool) + 'static) -> El {
    let beat = &BEATS[here()];
    el.shape_with_live(&beat.rev, move |size, _, shape| {
        let (shape, more) = draw(size, shape);
        if more {
            beat.next()
        }
        shape
    })
}

/// The line `key` slides along `path`, which starts when the line first shows. The element that
/// comes with it keeps it going and has to be drawn too.
pub fn slide(key: u64, path: impl Fn(f32) -> [f32; 3] + Send + 'static) -> (Slide, El) {
    travel(key, move |t| {
        let [x, start, end] = path(t);
        [x, 0., start, end]
    })
}

/// The same for something that also goes up and down: x, y, and how clear both ends are.
pub fn travel(key: u64, path: impl Fn(f32) -> [f32; 4] + Send + 'static) -> (Slide, El) {
    let beat = &BEATS[HERE.get() as usize];
    let mut all = SLIDES[beat.place as usize].lock().unwrap();
    all.retain(|k| k.seen.elapsed() < Duration::from_secs(3));
    if !all.iter().any(|k| k.key == key) {
        all.push(Kept {
            key,
            slide: Slide {
                place: Live::new([0.; 2]),
                start: Live::new(1.),
                end: Live::new(0.),
            },
            path: Box::new(path),
            began: if moment().is_some() { 0. } else { seconds() },
            seen: Instant::now(),
        });
    }
    let kept = all.iter_mut().find(|k| k.key == key).unwrap();
    kept.seen = Instant::now();
    if moment().is_some() {
        kept.go()
    }
    let slide = kept.slide.clone();
    drop(all);
    beat.next();
    let clock = canvas_with_live(&beat.rev, move |_, _, shape| {
        beat.next();
        shape
    });
    (slide, clock.absolute(0., 0.).size(1., 1.))
}

/// Themes in `draw` move, in this place.
pub fn moving<T>(place: Option<Place>, draw: impl FnOnce() -> T) -> T {
    let old = PLACE.replace(place);
    let result = draw();
    PLACE.set(old);
    result
}

pub fn on() -> bool {
    PLACE.get().is_some()
}

pub fn beat() -> Option<&'static Beat> {
    let beat = &BEATS[PLACE.get()? as usize];
    // Screens are built every second, which also starts a theme again that was at rest.
    beat.next();
    Some(beat)
}

/// A layer that `build` draws for a moment in seconds. At rest that is moment 0. It is called
/// long after the widget was built, so colours of the theme have to be looked up before.
pub fn layer(w: f32, h: f32, build: impl Fn(f64, Shape) -> Shape + 'static) -> El {
    drawn(w, h, false, build)
}

/// The same for much that moves less than a dot between two pictures. It is drawn at most 30
/// times a second.
pub fn slow_layer(w: f32, h: f32, build: impl Fn(f64, Shape) -> Shape + 'static) -> El {
    drawn(w, h, true, build)
}

fn drawn(w: f32, h: f32, slow: bool, build: impl Fn(f64, Shape) -> Shape + 'static) -> El {
    match beat() {
        Some(beat) => canvas_with_live(
            if slow { &beat.slow } else { &beat.rev },
            move |_, _, shape| {
                beat.next();
                build(seconds(), shape)
            },
        ),
        None => canvas(build(0., Shape::new())),
    }
    .absolute(0., 0.)
    .size(w, h)
}

/// The same number between 0 and 1 for the same `n`.
pub fn chance(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 13)).wrapping_mul(0xC2B2_AE35);
    ((x ^ (x >> 16)) >> 8) as f32 / (1u32 << 24) as f32
}

/// A slow wave between -1 and 1 that is 0 at rest.
pub fn wave(t: f64, period: f64) -> f32 {
    (t / period * std::f64::consts::TAU).sin() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chance_is_spread_out_and_repeats() {
        let all: Vec<_> = (0..1000).map(chance).collect();
        assert!(all.iter().all(|x| (0. ..1.).contains(x)));
        let mean = all.iter().sum::<f32>() / 1000.;
        assert!((0.45..0.55).contains(&mean), "{mean}");
        assert_eq!(chance(7), chance(7));
    }
}
