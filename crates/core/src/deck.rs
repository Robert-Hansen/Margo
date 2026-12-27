use super::*;
use serde_json::json;

pub fn collect() -> telemetry::Data {
    let data = FEED
        .get()
        .map_or_default(|(f, _)| f.lock().unwrap().clone());
    #[cfg(debug_assertions)]
    if std::env::var_os("MARGO_SAMPLE").is_some() {
        return telemetry::sampled(data);
    }
    data
}

pub struct Deck {
    pub folder: folder::State,
    pub profile: u64,
    pub profiles: profiles::Manager,
    pub tools: extras::Tools,
    pub adjusting: Option<(String, f32)>,
    pub swipe: Swipe,
    /// How much smaller the main window is drawn on a small screen.
    pub zoom: std::cell::Cell<f32>,
    /// The size that the main window was told last, and the zoom it was told at.
    pub zoomed: std::cell::Cell<((f32, f32), f32)>,
    pub keyboard_menu: rune_kit::ComboboxState,
    pub sensors: [rune_kit::ComboboxState; 4],
    pub names: Vec<usize>,
    pub sidebar: screens::Sidebar,
    pub remove: Option<usize>,
    pub screen_hover: Option<usize>,
    pub backup: backup::Form,
    pub others: others::Form,
    pub search: rune::TextEdit,
    pub finder: finder::Finder,
    pub work: work::Work,
    pub arrows: controls::Arrows,
    pub motion_menu: rune_kit::ComboboxState,
    pub font_menu: rune_kit::ComboboxState,
    pub custom: appearance::Accent,
    pub widget_font: String,
    pub chart_settings: charts::motion::Settings,
    pub updates: updates::Updates,
    pub release: release::State,
    pub lookup: lookup::Lookup,
    pub rolls: dice::Rolls,
    pub work_input: rune::TextEdit,
    pub question: twitch::Form,
    /// A person or port for the UniFi widgets.
    pub home: unifi::Form,
    pub home_menus: [rune_kit::ComboboxState; 2],
    pub layouts: layout::Layouts,
    /// Whether the display stands upright, and the widgets lie on the tall grid.
    pub tall: bool,
    pub edit: layout::Editor,
    pub data: telemetry::Data,
    pub options: options::Options,
    pub region: usize,
    pub mixer: usize,
    pub setup: setup::Setup,
    pub panel: usize,
    pub music: music::State,
    pub ytm: ytm::State,
    pub voice: voice::State,
    pub strip: strip::Strip,
    pub quick: strip::Quick,
    /// The timer that is being edited.
    pub timer: usize,
    pub bells: timers::Shared,
    pub rain: rain::Shared,
    pub power: power::Shared,
    pub power_setup: power::Setup,
    pub lag: lag::Shared,
    pub lag_setup: lag::Setup,
    pub own: own::Shared,
    pub own_setup: own::Setup,
    pub race: race::Shared,
    pub race_setup: race::Setup,
    pub links: links::Shared,
    pub agents: agents::Shared,
    pub messages: messages::Shared,
    pub needs: needs::Needs,
    pub stacks: stacks::Stacks,
    pub day: day::Shared,
    /// The menu of programs in the settings of the day.
    pub day_menu: rune_kit::ComboboxState,
    pub link_form: links::Form,
    pub scenes: scenes::State,
    /// The page of the first-start guide that is open.
    pub guide: Option<guide::Step>,
    /// When movement was drawn last.
    pub painted: Option<Instant>,
    /// When the main window last showed new values.
    pub looked: Option<Instant>,
    pub nudged: Option<Instant>,
    pub music_delay: std::sync::Arc<std::sync::atomic::AtomicU8>,
    pub theme: usize,
    pub looks: themes::Looks,
    pub theming: themes::Draft,
    pub slots: [usize; 12],
    pub page: usize,
    pub identify: identify::Identify,
    pub display_titles: Vec<String>,
    pub displays: Vec<rune::Display>,
    pub selected: usize,
    pub active: bool,
    pub output: Option<rune::OverlayHandle<Deck>>,
    pub controller: Option<rune::AppHandle<Deck>>,
    pub pick: Option<usize>,
    pub sys: System,
    pub last: Instant,
    pub history: [f32; 24],
    pub activity: instruments::History,
    pub sessions: instruments::Sessions,
    pub end: Option<Instant>,
    pub access: access::Session,
    pub notices: notices::Queue,
    pub commands: commands::State,
    pub status: notices::Status,
    pub support: support::State,
}

pub fn init() -> Deck {
    init_profile(0)
}

pub fn layout_file_ok(bytes: &[u8]) -> bool {
    match bytes.len() {
        13 | 29 => bytes[..12]
            .iter()
            .all(|&slot| usize::from(slot) < TYPES.len()),
        _ => bytes.get(29..).and_then(layout::decode).is_some(),
    }
}

pub fn init_profile(profile: u64) -> Deck {
    load(profile, true)
}

/// A profile that is not in use, to save it or to show its screens. No video plays.
pub fn glance(profile: u64) -> Deck {
    load(profile, false)
}

fn load(profile: u64, used: bool) -> Deck {
    #[cfg(any(test, feature = "testing"))]
    margo_themes_gallery::install();
    let mut sys = System::new();
    if used {
        sys.refresh_cpu_usage();
        sys.refresh_memory();
    }
    let bytes = if profiles::stored() {
        // Damaged screens are put aside. The theme and the options in the same file still count.
        let mut bytes = Vec::new();
        let _ = profiles::read(profile, "layout.bin", |b| {
            bytes = b.to_vec();
            layout_file_ok(b).then_some(())
        });
        bytes
    } else {
        Vec::new()
    };
    let theme = bytes.get(12).copied().unwrap_or(4) as usize % HUES.len();
    let slots = bytes
        .get(..12)
        .map(<[u8]>::to_vec)
        .and_then(|v| v.try_into().ok())
        .filter(|v: &[u8; 12]| v.iter().all(|&x| usize::from(x) < TYPES.len()))
        .map_or(DEFAULT, |v| v.map(usize::from));
    let mut options = [0, 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    if let Some(b) = bytes.get(13..29) {
        options.copy_from_slice(b);
        if !bytes[29..].starts_with(b"GRID3")
            && !bytes[29..].starts_with(b"GRID4")
            && !bytes[29..].starts_with(b"GRID5")
            && !bytes[29..].starts_with(b"GRID6")
            && !bytes[29..].starts_with(b"GRID7")
        {
            options[10..15].fill(0)
        }
    }
    let options = options::Options::from(options);
    let mut history = [0.; 24];
    if used && std::env::args().any(|a| a == "--snap") {
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_cpu_usage();
        history[23] = sys.global_cpu_usage();
        #[cfg(debug_assertions)]
        if std::env::var_os("MARGO_SAMPLE").is_some() {
            history[23] = 24.
        }
    }
    let layouts = bytes.get(29..).and_then(layout::decode).unwrap_or_else(|| {
        (0..3)
            .map(|p| layout::preset(p, &slots, !options.slots))
            .collect()
    });
    let names = load_names(&bytes, layouts.len());
    let looks = themes::read(&bytes, &names);
    let mut deck = Deck {
        looks,
        theming: Default::default(),
        folder: Default::default(),
        profile,
        profiles: Default::default(),
        names,
        sidebar: screens::Sidebar::new(screens::read_titles(&bytes, layouts.len())),
        remove: None,
        screen_hover: None,
        backup: Default::default(),
        others: Default::default(),
        search: rune::TextEdit::new(""),
        finder: Default::default(),
        arrows: Default::default(),
        motion_menu: Default::default(),
        font_menu: Default::default(),
        custom: appearance::Accent::load(profile),
        widget_font: studio::load(profile),
        chart_settings: charts::motion::Settings::load(profile),
        updates: Default::default(),
        release: Default::default(),
        lookup: Default::default(),
        rolls: Default::default(),
        work: work::Work::load(profile, &layouts),
        work_input: rune::TextEdit::new(""),
        question: Default::default(),
        home: Default::default(),
        home_menus: Default::default(),
        tools: if profiles::stored() {
            extras::Tools::load(profile, &layouts, used)
        } else {
            extras::Tools::default()
        },
        adjusting: None,
        swipe: Swipe::new(layouts.len()),
        zoom: std::cell::Cell::new(1.),
        zoomed: Default::default(),
        keyboard_menu: Default::default(),
        sensors: Default::default(),
        layouts,
        tall: false,
        edit: layout::Editor::default(),
        data: collect(),
        options,
        region: 0,
        mixer: 0,
        setup: Default::default(),
        panel: 2,
        music: Default::default(),
        ytm: ytm::State::default(),
        voice: Default::default(),
        strip: strip::Strip::load(),
        timer: 0,
        bells: Default::default(),
        rain: Default::default(),
        power: Default::default(),
        power_setup: Default::default(),
        lag: Default::default(),
        lag_setup: Default::default(),
        own: Default::default(),
        own_setup: Default::default(),
        race: Default::default(),
        race_setup: Default::default(),
        links: Default::default(),
        agents: Default::default(),
        messages: Default::default(),
        needs: Default::default(),
        stacks: Default::default(),
        day: Default::default(),
        day_menu: Default::default(),
        link_form: Default::default(),
        scenes: scenes::State::load(),
        guide: None,
        painted: None,
        looked: None,
        nudged: None,
        music_delay: Default::default(),
        theme,
        slots,
        page: 0,
        identify: Default::default(),
        display_titles: vec![],
        displays: vec![],
        selected: 0,
        active: false,
        output: None,
        controller: None,
        quick: Default::default(),
        pick: Some(0),
        sys,
        last: Instant::now(),
        history,
        activity: Default::default(),
        sessions: Default::default(),
        end: None,
        access: access::Session::load(),
        notices: Default::default(),
        commands: commands::State::load(),
        status: Default::default(),
        support: support::load(),
    };
    charts::panel::restore_layouts(&mut deck.layouts, &deck.work);
    instruments::load(&mut deck);
    if let Some(item) = deck.layouts[0]
        .first()
        .filter(|item| folder::holds(item.kind))
    {
        let id = item.id;
        folder::select(&mut deck, id);
    }
    instruments::History::sample(&mut deck);
    deck
}

pub fn tint(s: &Deck) -> Color {
    studio::local_accent()
        .or_else(themes::accent)
        .or_else(|| s.custom.color())
        .unwrap_or_else(|| studio::accent(s.theme))
}

pub fn sync(s: &Deck) {
    if let Some(o) = &s.output {
        // It can be changed in Windows at any time.
        if let Some(d) = s.displays.get(s.selected) {
            let monitor = refresh_rate(d.name.as_deref()).unwrap_or(60);
            themes::motion::set_rate(s.chart_settings.pictures(monitor));
        }
        let (slots, page, history, end) = (s.slots, s.page, s.history, s.end);
        let last = s.last;
        let theme = s.theme;
        let strip = s.strip;
        let in_use = &s.profiles.book.profiles[s.profiles.current];
        let in_use = in_use.name.clone();
        let track = s.music.track.clone();
        let rgb = s.custom.rgb;
        let profile = s.profile;
        let work = s.work.clone();
        let sessions = s.sessions.clone();
        let rolls = s.rolls.clone();
        let updates = s.updates.clone();
        let widget_font = s.widget_font.clone();
        let chart_settings = s.chart_settings;
        let options = s.options;
        let mut layouts = s.layouts.clone();
        let tall = s.tall;
        let live_preview = s.edit.live_preview();
        let activity = s.activity.clone();
        let media = s.tools.media.clone();
        let timers = (s.tools.elapsed, s.tools.running);
        let names = s.names.clone();
        let titles = s.sidebar.titles.clone();
        let looks = s.looks.clone();
        let data = s.data.clone();
        o.update(move |d, tx| {
            // New numbers alone apply at once. Otherwise the toolkit would let everything on the
            // display glide to its new place, and draw it for most of every second. Charts and
            // digits move by themselves.
            let changed = d.edit.mirroring() && live_preview.is_none()
                || d.strip.dim != strip.dim
                || (d.profile, d.page, d.theme, d.options) != (profile, page, theme, options)
                || d.layouts != layouts;
            if changed {
                tx.animated()
            } else {
                tx.instant()
            }
            layout::touch::reconcile(d, profile, page, &names, &mut layouts);
            d.edit.mirror_preview(live_preview);
            if d.profile != profile
                || d.page != page
                || d.folder.open.is_some_and(|id| {
                    !layouts
                        .iter()
                        .flatten()
                        .any(|r| r.kind == kinds::FOLDER && r.id == id)
                })
            {
                d.ytm.dismiss();
                d.voice.open = false;
                {
                    let mut hub = d.links.lock().unwrap();
                    hub.unifi.open.clear();
                    let twitch = &mut hub.twitch;
                    twitch.typing = None;
                    twitch.picking = None;
                    twitch.choosing = None;
                    twitch.back = None
                }
                d.music.open = false;
                d.folder.close()
            }
            if d.profile != profile {
                d.profile = profile;
                d.work = work;
                d.sessions = sessions;
                d.rolls = rolls;
                d.updates = updates;
                d.swipe = Swipe::new(layouts.len());
                d.adjusting = None;
                d.mixer = 0;
                (d.tools.elapsed, d.tools.running) = timers;
            }
            // New values start to move when they are drawn, after this.
            tx.wake_after(Duration::from_millis(16));
            d.strip = strip;
            d.quick.profile = in_use;
            d.quick.open &= !strip.dim;
            d.last = last;
            d.swipe.dots.tick();
            d.theme = theme;
            d.custom.rgb = rgb;
            d.music.track = track;

            d.ytm.tick();
            d.voice.tick();
            d.ytm.hush(d.voice.hushes());
            folder::tick(d);
            if d.page != page
                || layouts
                    .get(page)
                    .is_none_or(|list| !layout::seen(list).any(|r| r.kind == kinds::NOW_PLAYING))
            {
                d.music.open = false;
            }
            d.widget_font = widget_font;
            d.chart_settings = chart_settings;
            d.data = data;
            d.options = options;
            let resized = d.layouts.len() != layouts.len();
            if resized {
                d.swipe = Swipe::new(layouts.len())
            }
            d.names = names;
            d.sidebar.titles = titles;
            d.looks = looks;
            d.layouts = layouts;
            d.tall = tall;
            if !d.access.viewer
                && d.layouts
                    .get(page)
                    .is_some_and(|list| list.iter().any(|r| r.kind == ytm::KIND && r.mode == 1))
            {
                d.ytm.prepare();
            }
            let lyrics = d
                .layouts
                .get(page)
                .is_some_and(|list| layout::seen(list).any(|r| r.kind == ytm::lines::KIND));
            d.ytm.follow(lyrics);
            if !d.access.viewer && guard::music_was_on() && !d.ytm.open {
                d.ytm.prepare()
            }
            let (discord, ask, forget, sign_out) = {
                let mut hub = d.links.lock().unwrap();
                let ask = std::mem::take(&mut hub.ask_discord);
                (hub.voice, ask, hub.forget_discord, hub.forget_music)
            };
            if discord && !d.access.viewer {
                d.voice.prepare();
            } else {
                d.voice = Default::default();
            }
            if ask {
                d.voice.connect()
            }
            let forgot = forget && d.voice.engine.is_some();
            if forgot {
                d.voice.send(json!({"op":"forget"}))
            }
            if sign_out {
                d.ytm.prepare()
            }
            let signed_out = sign_out && d.ytm.engine.is_some();
            if signed_out {
                d.ytm.send(json!({"op":"logout"}))
            }
            {
                let mut hub = d.links.lock().unwrap();
                hub.forget_discord &= !forgot;
                hub.forget_music &= !signed_out;
                hub.call = d.voice.in_call();
                hub.discord = d.voice.status.name();
                hub.heard_music(d.ytm.signed_in());
                hub.music_failed = !d.ytm.playback_error.is_empty()
            }
            d.tools.media = media;
            d.slots = slots;
            if resized || d.page != page {
                d.page = page;
                d.swipe.position(page, 0., None);
            }
            d.history = history;
            d.activity = activity;
            d.end = end;
            d.sys.refresh_memory()
        });
    }
}

pub fn stop(s: &mut Deck) {
    hide_output(s);
    output::remember(s);
}

pub fn hide_output(s: &mut Deck) {
    if let Some(o) = &s.output {
        o.update(|d, _| {
            layout::touch::cancel(d);
            d.quick.open = false;
            d.ytm = Default::default();
            d.links.lock().unwrap().music_failed = false;
            d.voice = Default::default();
            d.music.open = false;
            d.folder.close()
        });
        o.hide()
    }
    s.active = false;
}

/// How many displays there are and how large, for the log. Their names stay out of it.
fn sizes(displays: &[rune::Display]) -> String {
    let each: Vec<_> = displays
        .iter()
        .map(|d| {
            let (w, h) = d.size;
            format!("{w} × {h} at {:.0} %", d.scale * 100.)
        })
        .collect();
    match each.len() {
        0 => "No display".into(),
        1 => format!("1 display: {}", each[0]),
        n => format!("{n} displays: {}", each.join(", ")),
    }
}

pub fn refresh(s: &mut Deck, displays: Vec<rune::Display>) {
    let now = sizes(&displays);
    if now != sizes(&s.displays) {
        margo_log::info("displays", now)
    }
    let old = s.displays.get(s.selected);
    let retained = old.and_then(|d| {
        displays.iter().position(|v| {
            v.id == d.id && v.name == d.name && v.size == d.size && v.position == d.position
        })
    });
    if retained.is_none() && s.active {
        hide_output(s);
        s.setup.pending_output = output::load();
    }
    s.selected = retained
        .or_else(|| {
            displays
                .iter()
                .position(|d| matches!(d.size, (2560, 720) | (720, 2560)))
        })
        .or_else(|| displays.iter().position(|d| !d.primary))
        .unwrap_or(0);
    s.display_titles = platform::display_titles(&displays);
    s.displays = displays;
    layout::follow(s);
    output::restore(s);
}

pub fn start(s: &mut Deck) {
    let Some(d) = s.displays.get(s.selected) else {
        return;
    };
    let target = match &d.id {
        Some(id) => DisplayTarget::Id(id.clone()),
        None if d.primary => DisplayTarget::Primary,
        None => {
            s.status = t!("window-no-monitor-id").into();
            return;
        }
    };
    layout::follow(s);
    if let Some(o) = &s.output {
        o.set_display(target);
        sync(s);
        s.setup.utility = platform::utility_window();
        o.show();
        s.active = true;
        s.status.clear();
        output::remember(s);
    }
}

pub fn select_page(s: &mut Deck, p: usize) {
    if p >= s.layouts.len() {
        return;
    }
    for sensor in &mut s.sensors {
        sensor.close();
    }
    s.page = p;
    s.pick = Some(4 * p);
    layout::select(s, 0);
    startup::refresh_menu(s);
    if s.active {
        sync(s)
    }
}

pub fn change_screen(s: &mut Deck, i: usize) {
    s.page = i;
    if let Some(c) = &s.controller {
        let profile = s.profile;
        c.update(move |d, tx| {
            if d.profile != profile || i >= d.layouts.len() || profiles::busy(d) {
                return;
            }
            if (2..SETUP).contains(&d.panel) {
                d.panel = i + 2;
                tx.scroll_into_view(screens::row_key(d, i));
            }
            select_page(d, i)
        })
    }
}

// Bind each screen to its own compositor offset. During a drag, only the
// offsets change. The offscreen neighbor wraps without flying across the user.
pub struct Swipe {
    pub width: std::cell::Cell<f32>,
    pub offsets: Vec<rune::Live<[f32; 2]>>,
    pub dots: strip::Dots,
}

impl Swipe {
    pub fn new(count: usize) -> Self {
        Self {
            width: 0.0.into(),
            offsets: (0..count).map(|_| rune::Live::new([0., 0.])).collect(),
            dots: Default::default(),
        }
    }
}

impl Swipe {
    pub fn position(&self, center: usize, drag: f32, release: Option<f32>) {
        let width = self.width.get();
        if self.offsets.len() == 1 {
            self.offsets[0].snap([0., 0.]);
            return;
        }
        if drag != 0. || release.is_some_and(|v| v != 0.) {
            self.dots.show()
        }
        for (i, offset) in self.offsets.iter().enumerate() {
            let side = match (i + self.offsets.len() - center) % self.offsets.len() {
                0 => 0.,
                1 if self.offsets.len() == 2
                    && (drag > 0. || drag == 0. && release.is_some() && offset.get()[0] < 0.) =>
                {
                    -1.
                }
                1 => 1.,
                n if n + 1 == self.offsets.len() => -1.,
                _ => -3.,
            };
            let goal = [side * width + drag, 0.];
            if let Some(v) = release
                && (offset.get()[0] - goal[0]).abs() <= width + 0.5
            {
                offset.set_with_velocity(goal, [v, 0.]);
            } else {
                offset.snap(goal);
            }
        }
    }
}

// Every number from 2 up to `SETUP` is a screen.
pub const SETUP: usize = usize::MAX - 12;
pub const GALLERY: usize = usize::MAX - 11;
pub const SAVERS: usize = usize::MAX - 10;
pub const SHORTCUTS: usize = usize::MAX - 9;
pub const UPDATES: usize = usize::MAX - 8;
pub const ABOUT: usize = usize::MAX - 7;
pub const LOG: usize = usize::MAX - 6;
pub const WIDGETS: usize = usize::MAX - 5;
pub const BACKUP: usize = usize::MAX - 4;
pub const THEMES: usize = usize::MAX - 3;
pub const CONNECTIONS: usize = usize::MAX - 2;
pub const PROFILES: usize = usize::MAX - 1;
pub const PREFS: usize = usize::MAX;

pub fn display_name(s: &Deck, p: usize) -> String {
    if let Some(title) = s.sidebar.titles.get(p).filter(|v| !v.is_empty()) {
        return title.clone();
    }
    screen_name(s.names.get(p).copied().unwrap_or(p))
}

pub fn save(s: &mut Deck) {
    if s.access.viewer {
        return;
    }
    startup::refresh_menu(s);
    let mut bytes = s.slots.map(|x| x as u8).to_vec();
    bytes.push(s.theme as u8);
    bytes.extend(<[u8; 16]>::from(s.options));
    layout::encode(&s.layouts, &mut bytes);
    themes::write(&mut bytes, &s.looks, &s.names);
    screens::write_titles(&mut bytes, &s.sidebar.titles);
    bytes.extend(b"NAME");
    for n in &s.names {
        bytes.extend((*n as u32).to_le_bytes())
    }
    s.tools.save_media(&s.layouts);
    let work_saved = s.work.save();
    s.status = if !work_saved
        || (profiles::stored() && profiles::write(s.profile, "layout.bin", &bytes).is_err())
    {
        t!("common-save-failed").into()
    } else {
        Default::default()
    };
    if s.active {
        sync(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_are_logged_when_they_change() {
        let display = |size, scale| rune::Display {
            id: None,
            name: Some(r"\\.\DISPLAY1".into()),
            size,
            position: (0, 0),
            scale,
            primary: false,
        };
        let one = vec![display((3840, 2160), 1.5)];
        let two = vec![display((3840, 2160), 1.5), display((2560, 720), 1.)];
        let mut s = init();
        for displays in [&one, &one, &two, &two, &vec![], &one] {
            refresh(&mut s, displays.clone())
        }
        let lines = margo_log::lines().into_iter();
        let lines = lines.filter(|l| l.part == "displays");
        let texts: Vec<_> = lines.map(|l| (l.text, l.times)).collect();
        let one = "1 display: 3840 × 2160 at 150 %";
        let two = "2 displays: 3840 × 2160 at 150 %, 2560 × 720 at 100 %";
        let expected = [one, two, "No display", one].map(|t| (t.to_owned(), 1));
        assert_eq!(texts, expected);
    }
}
