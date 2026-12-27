//! Screens for the pictures in the documentation, filled with made up apps, songs and people.
//! Only a debug build has this. `scripts/showcase.py` starts it with a plan like
//! `cassette|music.1:0,0,24,8|dice.0.2:24,0,8,8`: a theme, then widgets with mode, style and
//! place.
pub use margo_ui_settings::shows::*;

use super::*;

pub const LOAD: fn(f32) -> f32 = |t| wave(t, 1., 42., 26.);
pub const GRAPHICS: fn(f32) -> f32 = |t| wave(t, 4., 66., 22.);
pub const HEAT: fn(f32) -> f32 = |t| wave(t / 3., 5., 61., 6.);
pub const TRAFFIC: fn(f32) -> [f32; 2] = |t| {
    [
        wave(t, 6., 5.2e6, 4e6).max(0.),
        wave(t, 7., 9e5, 7e5).max(0.),
    ]
};

/// Puts made up values in place of the real ones, which arrive each second.
pub fn follow(s: &mut Deck) {
    if !on() {
        return;
    }
    let now = moment();
    let past = |n: usize| (0..n).map(move |i| now - (n - 1 - i) as f32);
    s.history = std::array::from_fn(|i| LOAD(now - (23 - i) as f32));
    s.data.gpu = [Some(HEAT(now)), Some(GRAPHICS(now))];
    for (key, value) in [("gpu-temp", HEAT(now)), ("gpu-load", GRAPHICS(now))] {
        if let Some(m) = s.data.gpu_metrics.iter_mut().find(|m| m.key == key) {
            m.value = Some(value)
        }
    }
    s.data.power = None;
    s.data.air = Some([24., 6., 11.]);
    s.data.hardware = vec![devices::Sensor {
        key: "cpu".into(),
        name: "CPU package".into(),
        short: "Package".into(),
        value: Some(HEAT(now + 3.) - 8.),
        unit: "°C",
        max: 100.,
    }];
    s.data.rates = Some(TRAFFIC(now).map(f64::from));
    let song = &mut s.music.track;
    song.title = "Night Train".into();
    song.artist = "The Quiet Hours".into();
    song.playing = true;
    song.length = 214.;
    song.position = 74. + now as f64 % 120.;
    s.data.drives = [
        ("System", 312, 500),
        ("Games", 1480, 2000),
        ("Archive", 610, 1000),
    ]
    .map(|(name, used, all)| (name.into(), used * 1_000_000_000, all * 1_000_000_000))
    .into();
    let a = &mut s.activity;
    a.samples = past(60)
        .map(|t| [LOAD(t), MEMORY(t), GRAPHICS(t)].map(Some))
        .collect();
    a.traffic = past(60).map(|t| Some(TRAFFIC(t))).collect();
    a.temperatures = past(60).map(|t| Some(HEAT(t))).collect();
    a.cores = (0..16)
        .map(|i| wave(now, i as f32 * 1.7, 45., 40.).clamp(2., 100.))
        .collect();
    game::show(now)
}

/// The screens of the plan. `/` stands between them.
pub fn screens() -> Vec<String> {
    let plan = PLAN.as_deref().unwrap_or("neptune|clock-face:0,0,16,12");
    plan.split('/').map(String::from).collect()
}

/// Whether the picture is of a display that stands upright, from `--size 360x1280`.
fn upright() -> bool {
    let size = std::env::args().skip_while(|a| a != "--size").nth(1);
    let sides = size.as_deref().and_then(|size| size.split_once('x'));
    sides.is_some_and(|(w, h)| w.parse::<u32>().ok() < h.parse::<u32>().ok())
}

pub fn build(s: &mut Deck) {
    let mut plans = screens();
    let first = s.profile as usize % plans.len();
    plans.rotate_left(first);
    while s.layouts.len() < plans.len() {
        add_screen(s);
    }
    s.page = 0;
    for (p, plan) in plans.iter().enumerate() {
        lay(s, p, plan)
    }
    layout::turn_all(s, upright())
}

pub fn lay(s: &mut Deck, p: usize, plan: &str) {
    let mut parts = plan.split('|');
    let name = parts.next().unwrap_or_default();
    s.layouts[p].clear();
    for part in parts {
        let (what, place) = part.split_once(':').expect("name:x,y,w,h");
        let mut what = what.split('.');
        let kind = what.next().unwrap_or_default();
        let mut number = || what.next().map_or(0, |n| n.parse().unwrap());
        let (mode, face) = (number(), number());
        let at: Vec<i32> = place.split(',').map(|n| n.parse().unwrap()).collect();
        let mut r = layout::placed(kinds::named(kind).expect(kind), at[0], at[1], at[2], at[3]);
        r.mode = mode;
        r.face = face;
        if kinds::is_counter(r.kind) {
            r.id = layout::fresh_id()
        }
        s.layouts[p].push(r);
        fill(s, r)
    }
    dress(s, p, name)
}

pub fn dress(s: &mut Deck, p: usize, name: &str) {
    let theme = themes::all().iter().copied().find(|t| t.slug() == name);
    if let Some(theme) = theme {
        s.looks.insert(s.names[p], theme);
    }
}

/// A setting with commas between its parts.
pub fn list(name: &str) -> Vec<String> {
    let text = std::env::var(name).unwrap_or_default();
    let parts = text.split(',').filter(|t| !t.is_empty());
    parts.map(String::from).collect()
}

/// Every so many seconds the next theme or profile, if the film asks for it.
pub fn turn(s: &mut Deck, now: Instant) {
    static TURNS: std::sync::Mutex<Option<(Instant, usize)>> = std::sync::Mutex::new(None);
    let every = std::env::var("MARGO_TURN")
        .ok()
        .and_then(|t| t.parse().ok());
    let Some(every): Option<f32> = every else {
        return;
    };
    let mut turns = TURNS.lock().unwrap();
    let (at, n) = turns.get_or_insert((now, 0));
    if now.duration_since(*at).as_secs_f32() < every {
        return;
    }
    (*at, *n) = (now, *n + 1);
    let (themes, profiles) = (list("MARGO_THEMES"), list("MARGO_PROFILES"));
    if !themes.is_empty() {
        dress(s, 0, &themes[*n % themes.len()])
    } else if !profiles.is_empty() {
        profiles::shortcut(s, *n % profiles.len() + 1)
    }
}

pub fn scene(s: &mut Deck) {
    let _ = *START;
    ytm::film::songs(s);
    s.ytm.open = false;
    voice::call_scene(s);
    links::scene(s);
    battery::show();
    build(s);
    follow(s);
    s.panel = 2;
    let names = list("MARGO_PROFILES");
    if !names.is_empty() {
        profiles::show(s, &names);
        // A profile is there once it has a saved layout.
        for id in (0..names.len() as u64).rev() {
            let _ = std::fs::create_dir_all(format!("profiles/{id}"));
            s.profile = id;
            save(s)
        }
    }
    s.sidebar.titles = list("MARGO_TITLES")
}

/// The music player.
pub fn songs(s: &mut Deck) {
    scene(s);
    s.ytm.open = true
}

/// The preferences, with a light window.
pub fn prefs(s: &mut Deck) {
    scene(s);
    s.panel = PREFS;
    s.options.colors = options::LIGHT
}

/// The page with the themes.
pub fn themes(s: &mut Deck) {
    scene(s);
    themes::page_scene(s);
    build(s)
}

/// Runs each time the app looks around. Whether something moved.
pub fn poll(s: &mut Deck) -> bool {
    static LAST: std::sync::Mutex<Option<(Instant, u64)>> = std::sync::Mutex::new(None);
    if !on() || std::env::var_os("MARGO_MOMENT").is_some() {
        return false;
    }
    let now = Instant::now();
    let last = LAST.lock().unwrap().replace((now, s.profile));
    let (at, profile) = last.unwrap_or((now, s.profile));
    turn(s, now);
    if profile != s.profile {
        // Each profile begins with the screen of its number.
        ytm::film::songs(s);
        voice::call_scene(s);
        links::scene(s);
        build(s);
        s.sidebar.titles = list("MARGO_TITLES");
        let first = s.profile as usize % s.sidebar.titles.len().max(1);
        s.sidebar.titles.rotate_left(first);
        follow(s)
    }
    ytm::film::play_on(s, now - at)
}

pub fn fill(s: &mut Deck, r: layout::Widget) {
    let row = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    let work = s.work.clone();
    let show = |source: &str, rows| work.show(r.id, source, rows);
    match r.kind {
        kinds::RAIN => rain::pose(s),
        kinds::POWER => power::pose(s),
        kinds::LAG => lag::pose(s),
        kinds::RACE => race::pose(s),
        kinds::OWN => own::pose(s, r),
        kinds::STOCK => show(
            "MRGO",
            vec![row("MRGO  ·  USD", "128.40", "+1.35%  ·  May be delayed")],
        ),
        kinds::CRYPTO => show(
            "BTC-USD",
            vec![row("BTC-USD", "84210.50", "+2.10%  ·  24 h")],
        ),
        kinds::EXCHANGE => show("EUR/USD", vec![row("EUR/USD", "1.1042", "2026-12-24")]),
        kinds::RSS => show(
            "https://example.com/feed",
            vec![row(
                "The Daily Orbit",
                "A new ring found around Neptune",
                "example.com",
            )],
        ),
        kinds::NPM => show(
            "margo-theme",
            vec![row("margo-theme", "48210", "Downloads last week")],
        ),
        kinds::DEADLINE => {
            let day = Local::now().date_naive() + chrono::Days::new(12);
            show(&day.to_string(), vec![])
        }
        kinds::REPOSITORY => show(
            "margo/margo",
            vec![row("margo/margo", "2480 stars", "96 forks")],
        ),
        kinds::CI => show("margo/margo", vec![row("Tests", "success", "main")]),
        kinds::RELEASES => show(
            "margo/margo",
            vec![row("margo/margo", "v1.0.0", "2026-12-20")],
        ),
        kinds::PULLS => show(
            "margo/margo",
            vec![row("#42  ·  sam", "Add a theme with rain", "")],
        ),
        kinds::CHECKLIST => {
            show("Write the outline | Call Sam | Review", vec![]);
            work.keep(r.id, "Write the outline | Call Sam | Review".into(), 1)
        }
        kinds::WATER => {
            let mut sessions = s.sessions.0.lock().unwrap();
            sessions.entry(r.id).or_default().glasses = drinks::goals(r.mode)[1] / 2 + 1
        }
        kinds::SCOREBOARD => {
            let mut sessions = s.sessions.0.lock().unwrap();
            sessions.entry(r.id).or_default().scores = [3, 2]
        }
        kinds::TEMPO => {
            let mut sessions = s.sessions.0.lock().unwrap();
            sessions.entry(r.id).or_default().tempo = Some(124.)
        }
        kinds::COUNTER => instruments::Sessions::set_number(s, r.id, 7),
        kinds::DICE => instruments::Sessions::set_number(s, r.id, 304),
        kinds::COIN => instruments::Sessions::set_number(s, r.id, 0b110_1001_1101),
        kinds::TWITCH_CHAT if r.mode == 1 => show("bramble", vec![]),
        kinds::TWITCH_CHANNEL => show(
            ["pixelfern", "kofi_plays"][usize::from(r.mode == 1)],
            vec![],
        ),
        kinds::NOTE => show("Order new cables before Friday", vec![]),
        calendar::KIND => show("https://example.com/a.ics", calendar::show()),
        clipboard::KIND => clipboard::show(s, r.id),
        timers::KIND => timers::show(s, r.id, moment()),
        folder::MACRO => folder::show(s, r.id),
        kinds::HOUSE => s.links.lock().unwrap().house = house::House::sample(),
        kinds::MESSAGES => messages::pose(s, r.id),
        kinds::DAY => day::pose(s, r.id),
        kinds::AGENTS => *s.agents.lock().unwrap() = agents::Agents::sample(),
        _ => {}
    }
}
