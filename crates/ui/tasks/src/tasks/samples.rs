//! Made-up programs for pictures and tests.
use super::*;

/// The examples, with the full names their icons are found by.
pub const EXAMPLES: [(&str, &str, State, u64, Use); 6] = [
    (
        "Blender",
        "Blender",
        State::Running,
        8040,
        [31., 52., 6.4, 12.],
    ),
    (
        "Edge",
        "Microsoft Edge",
        State::Hung,
        3000,
        [12., 0., 3.1, 0.],
    ),
    (
        "Chrome",
        "Google Chrome",
        State::Running,
        15000,
        [9., 4., 4.8, 0.6],
    ),
    (
        "Discord",
        "Discord",
        State::Minimized,
        21000,
        [3., 1., 0.9, 0.1],
    ),
    (
        "VS Code",
        "Visual Studio Code",
        State::Running,
        5000,
        [2., 0., 1.7, 0.2],
    ),
    (
        "Steam",
        "Steam",
        State::Background,
        21000,
        [1., 0., 0.6, 38.],
    ),
];

/// Apps for the library, and for pictures of the widgets.
pub fn sample() -> Arc<Look> {
    static SAMPLE: LazyLock<Arc<Look>> = LazyLock::new(|| sample_at(0));
    SAMPLE.clone()
}

/// The same apps moving, for films of the widgets in the documentation. Never the real ones.
#[cfg(debug_assertions)]
pub fn filmed() -> Option<Arc<Look>> {
    static START: LazyLock<Option<Instant>> =
        LazyLock::new(|| std::env::var_os("MARGO_SAMPLE").map(|_| Instant::now()));
    static LAST: Mutex<Option<(usize, Arc<Look>)>> = Mutex::new(None);
    let n = START.as_ref()?.elapsed().as_secs() as usize / 2;
    let mut last = LAST.lock().unwrap();
    if last.as_ref().is_none_or(|l| l.0 != n) {
        *last = Some((n, sample_at(n)))
    }
    last.as_ref().map(|l| l.1.clone())
}

#[cfg(not(debug_assertions))]
pub fn filmed() -> Option<Arc<Look>> {
    None
}

/// The sample after so many more looks.
pub fn sample_at(looks: usize) -> Arc<Look> {
    // The examples look like the apps on this computer, where it has them.
    static ICONS: LazyLock<Vec<reader::Icon>> = LazyLock::new(|| {
        let names = EXAMPLES.map(|e| e.1);
        if cfg!(any(test, feature = "testing")) {
            return vec![Default::default(); names.len()];
        }
        reader::installed(&names)
    });
    let app = |i: usize, (name, _, state, open, uses): (&str, &str, State, u64, Use)| {
        let (icon, picture) = ICONS.get(i).cloned().unwrap_or_default();
        let past: VecDeque<Use> = (0..PAST)
            .map(|n| {
                let t = ((PAST - 1 - n) as f32 - looks as f32) * 0.55;
                let swing = |v: f32, seed: f32| {
                    let wave = (t + seed).sin() - seed.sin() + (t * 2.3 + seed).cos() - seed.cos();
                    (v * (1. + 0.16 * wave)).max(0.)
                };
                [
                    swing(uses[CPU], 1.),
                    swing(uses[GPU], 4.),
                    uses[MEMORY] * (1. + 0.01 * (t * 0.7).sin()),
                    swing(uses[DISK], 2.),
                ]
            })
            .collect();
        let uses = if looks == 0 { uses } else { past[PAST - 1] };
        App {
            key: name.to_lowercase(),
            name: name.into(),
            icon,
            picture,
            color: i,
            state,
            hung: (state == State::Hung).then(Instant::now),
            open,
            uses,
            calm: uses,
            past,
            ids: Vec::new(),
            windows: vec![1],
            mine: false,
            gentle: false,
        }
    };
    Arc::new(Look {
        apps: EXAMPLES
            .into_iter()
            .enumerate()
            .map(|(i, a)| app(i, a))
            .collect(),
        all: [64., 60., 23.7, 52.],
        rest: [6., 3., 6.2, 1.1],
        room: 32.,
    })
}

/// Seconds, up to a minute.
pub fn moment(seconds: u64) -> String {
    match seconds {
        0..=1 => "a moment".into(),
        2..=59 => format!("{seconds} seconds"),
        _ => time(seconds),
    }
}

/// Screens for pictures of the widgets.
pub fn scene(s: &mut Deck, which: usize) {
    let plan: &[(usize, [i32; 4])] = match which {
        0 => &[(LIST, [0, 0, 28, 12]), (LIST, [28, 0, 20, 6])],
        1 => &[(DETAILS, [0, 0, 28, 12]), (DETAILS, [28, 0, 20, 6])],
        2 => &[(SHARE, [0, 0, 30, 12]), (SHARE, [30, 0, 18, 6])],
        3 => &[(BLOCKS, [0, 0, 30, 12]), (BLOCKS, [30, 0, 18, 8])],
        4 => &[
            (BUSIEST, [0, 0, 10, 12]),
            (ONE, [10, 0, 10, 12]),
            (HELP, [20, 0, 10, 12]),
            (ICONS, [30, 0, 18, 12]),
        ],
        _ => &[
            (BUSIEST, [0, 0, 7, 6]),
            (ONE, [7, 0, 7, 6]),
            (HELP, [14, 0, 7, 6]),
            (ICONS, [21, 0, 6, 4]),
            (LIST, [27, 0, 16, 6]),
            (SHARE, [0, 6, 14, 5]),
            (BLOCKS, [14, 6, 16, 6]),
            (ONE, [30, 6, 8, 6]),
        ],
    };
    s.layouts[0] = plan
        .iter()
        .map(|&(kind, [x, y, w, h])| layout::placed(kind, x, y, w, h))
        .collect();
    s.data.rates = Some([4.1e6, 0.5e6]);
    for (n, r) in s.layouts[0].iter().enumerate() {
        if r.kind == ONE && n != 7 {
            s.work.set(r.id, "chrome\nChrome".into(), 0)
        }
    }
}
