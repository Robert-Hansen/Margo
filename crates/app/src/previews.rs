//! Scenes with made-up data, for pictures and tests. `--scene` opens one of them.
use super::*;

type Scene = (&'static str, fn(&mut Deck));

fn sample_release() -> release::Offer {
    release::Offer {
        version: "0.2.0".parse().expect("preview version"),
        page: String::new(),
        name: "Margo-Setup.exe".into(),
        url: String::new(),
        size: 38_000_000,
        sums: String::new(),
    }
}

/// Rain comes and an agent asks while people play, and its widget is on another screen.
pub fn needs_scene(s: &mut Deck) {
    rain::telling(s);
    agents::busy(s);
    let agents = s.layouts[0].clone();
    guide::ready_scene(s, 0);
    s.layouts.truncate(1);
    s.layouts.push(agents);
    s.names = vec![0; 2];
    s.page = 0
}

/// Somebody rings as well.
fn needs_door_scene(s: &mut Deck) {
    needs_scene(s);
    let play = s.layouts.clone();
    unifi::ringing(s);
    let doors = s.layouts[0].clone();
    s.layouts = play;
    s.layouts.push(doors);
    s.names = vec![0; 3];
    s.page = 0
}

/// As if Margo had come from a release, with a newer one there.
fn updates_scene(s: &mut Deck) {
    // An address that never belongs to anybody.
    s.release.repository = Some("https://example.com/margo");
    s.release.kind = release::Kind::Installer;
    s.release.step = release::Step::Offered(sample_release());
    s.release.choice.checked = Local::now().timestamp();
    s.panel = UPDATES
}

fn about_scene(s: &mut Deck) {
    updates_scene(s);
    s.panel = ABOUT;
    let _ = s.support.graphics.set("Intel Arc A750".into());
    s.displays = vec![
        rune::Display {
            id: None,
            name: None,
            position: (0, 0),
            size: (3840, 2160),
            scale: 1.5,
            primary: true,
        },
        rune::Display {
            id: None,
            name: None,
            position: (0, 2160),
            size: (2560, 720),
            scale: 1.,
            primary: false,
        },
    ];
    s.selected = 1;
}

/// Lines of every level, one with three rows, and a song that does not play.
fn log_scene(s: &mut Deck) {
    use margo_log::Level::{Debug, Error, Info, Warning};

    let lines = [
        (Info, "app", "Margo 0.1.0 starts on Windows"),
        (
            Info,
            "displays",
            "2 displays: 3840 × 2160 at 150 %, 2560 × 720 at 100 %",
        ),
        (Debug, "sensors", "Read 14 sensors in 31 ms"),
        (
            Debug,
            "sensors",
            "No processor temperature. Libre Hardware Monitor does not answer",
        ),
        (Info, "music", "Player started, output: speakers, 48 kHz"),
        (Debug, "displays", "Display 2 disconnected"),
        (
            Info,
            "displays",
            "Display 2 is back after 12 s, overlay shown again",
        ),
        (Info, "app", "Turned to screen <name>"),
        (Info, "media", "Opened 4 pictures from <folder>"),
        (Info, "music", "Play <song>"),
        (Debug, "music", "Next song is ready, 3.1 MB"),
        (
            Warning,
            "connections",
            "Discord does not answer, trying again when it opens",
        ),
        (Info, "connections", "Discord connected"),
        (Debug, "weather", "Forecast from open-meteo in 212 ms"),
        (
            Error,
            "app",
            "Margo crashed: index out of bounds: the len is 3 but the index is 3\nat ui/media/src/playback.rs:214\ncrash 1 of 3 in ten minutes",
        ),
        (Info, "guard", "Started again after 1.4 s, music went on"),
        (
            Debug,
            "weather",
            "open-meteo timed out after 10 s, next try in 5 min",
        ),
        (Info, "weather", "open-meteo works again"),
        (Info, "updates", "Margo is up to date"),
        (Debug, "music", "Client 1 of 3 refused: LOGIN_REQUIRED"),
        (Error, "music", "YouTube refused the song: LOGIN_REQUIRED"),
    ];
    let start = chrono::DateTime::UNIX_EPOCH.with_timezone(&Local);
    let recent = [
        (Info, "app", "Settings saved"),
        (
            Warning,
            "sensors",
            "Graphics card did not answer in time, kept the last value",
        ),
        (Info, "music", "Paused"),
        (Info, "displays", "Turned to screen 2"),
    ];
    let earlier = std::iter::once((Error, "music", "The player stopped before playback began"))
        .chain((0..8).map(|_| (Debug, "sensors", "Read 14 sensors in 31 ms")));
    let made = earlier
        .chain(lines)
        .chain(recent.into_iter().cycle().take(31))
        .enumerate();
    let made = made.map(|(i, (level, part, text))| margo_log::Line {
        number: i as u64,
        // A little over an hour, not quite evenly.
        time: start + Duration::from_secs(52_644 + i as u64 * 64 + i as u64 * 37 % 60),
        level,
        part: part.into(),
        text: text.into(),
        times: if i == 20 { 4 } else { 1 },
    });
    s.support.made = Some(made.collect());
    // Not translated: only for a picture.
    s.ytm.playback_error = "LOGIN_REQUIRED".into();
    updates_scene(s);
    prefs::go(s, LOG);
    let warning = |l: &&margo_log::Line| l.level == Warning;
    let number = s.support.shown.iter().rfind(warning).map(|l| l.number);
    number.into_iter().for_each(|n| s.support.select(n));
}

/// In the main window.
pub const WINDOW: &[Scene] = &[
    ("voice-call", voice::call_scene),
    ("voice-idle", voice::idle_scene),
    ("voice-connect", voice::connect_scene),
    ("voice-screen", voice::screen_scene),
    ("music-search", ytm::search_scene),
    ("music-library", ytm::channels_scene),
    ("music-channels", ytm::channel_settings_scene),
    ("music-pick-channel", ytm::channel_picker_scene),
    ("music-pick-discord", ytm::discord_picker_scene),
    ("music-playback", ytm::playback_scene),
    ("music-sound", ytm::sound_scene),
    ("music-equalizer", ytm::equalizer_scene),
    ("music-stats", ytm::stats_scene),
    ("music-song-menu", ytm::menu_scene),
    ("music-queue-menu", ytm::queue_menu_scene),
    ("music-add-to", ytm::add_scene),
    ("music-erase-stats", ytm::erase_scene),
    ("music-pick-sleep", ytm::sleep_scene),
    ("music-sleeping", ytm::sleeping_scene),
    ("music-lyrics", ytm::lyrics_settings_scene),
    ("music-empty", ytm::empty_scene),
    ("show", shows::scene),
    ("show-prefs", shows::prefs),
    ("show-songs", shows::songs),
    ("show-themes", shows::themes),
    ("music-app", ytm::scene),
    ("music-expanded", ytm::expanded_scene),
    ("music-discord-fields", ytm::discord_fields_scene),
    ("music-discord", ytm::discord_scene),
    ("music-appearance", ytm::appearance_scene),
    ("music-content", ytm::content_scene),
    ("music-settings", ytm::settings_scene),
    ("music-likes", ytm::likes_scene),
    ("music-confirm", ytm::confirm_scene),
    ("music-loading", ytm::loading_scene),
    ("music-home", ytm::home_scene),
    ("music-album", ytm::album_scene),
    ("music-results", ytm::results_scene),
    ("music-artist", ytm::artist_scene),
    ("music-no-lyrics", ytm::alike_scene),
    ("music-undo", ytm::undo_scene),
    ("music-calm", ytm::calm_scene),
    ("music-timed", ytm::timed_scene),
    ("youtube-music", |s| {
        music::scene(s);
        s.layouts[0][0].kind = ytm::KIND;
        s.layouts[0][0].mode = 0;
    }),
    ("music-player", music::scene),
    ("music-long", music::long_scene),
    ("mixers", layout::audio_scene),
    ("folder", layout::folder_scene),
    ("widefolder", layout::wide_folder_scene),
    ("profiles", profiles::scene),
    ("multi", profiles::multi_scene),
    ("regex", profiles::regex_scene),
    ("delete-profile", profiles::delete_scene),
    ("displays", |s| {
        refresh(s, rune::displays());
        s.panel = 0
    }),
    ("search", |s| prefs::search_scene(s, "dim")),
    ("search-nothing", |s| prefs::search_scene(s, "zebra")),
    ("search-found", |s| {
        prefs::go(s, 1);
        let place = finder::Place {
            page: 1,
            above: prefs::FINER.into(),
            key: "setting-Corners".into(),
        };
        prefs::unfold(s, &place);
        s.finder.found = Some(place)
    }),
    ("rule", |s| {
        profiles::scene(s);
        profiles::editor_scene(s)
    }),
    ("profile-menu", |s| {
        profiles::scene(s);
        s.profiles.all = true;
        profiles::menu_scene(s)
    }),
    ("recent", extras::recent_scene),
    ("video", playback::scene),
    ("keyboard", layout::keyboard_scene),
    ("media", layout::media_scene),
    ("sample", layout::sample_scene),
    ("screenmenu", |s| {
        s.panel = 2;
        layout::screen_menu(s, 0, rune::PointerPress { x: 132., y: 309. })
    }),
    ("rename", |s| {
        s.panel = 2;
        screens::begin(s, 0)
    }),
    ("remove-light", |s| {
        s.options.colors = options::LIGHT;
        s.panel = 2;
        confirm_remove(s, 0);
    }),
    ("remove", |s| {
        s.panel = 2;
        confirm_remove(s, 0);
    }),
    ("live", |s| s.panel = 2),
    ("accent-picker", |s| {
        s.panel = 1;
        appearance::open(s)
    }),
    ("studio", |s| {
        s.panel = 1;
        s.options.cards = options::STUDIO;
        s.theme = studio::VIOLET;
    }),
    ("font-menu", |s| {
        s.panel = 1;
        s.options.cards = options::STUDIO;
        s.theme = studio::VIOLET;
        s.font_menu
            .step(rune_kit::ComboboxEvent::Toggle { current: None });
    }),
    ("analytics", layout::analytics_scene),
    ("library-full", |s| {
        guide::ready_scene(s, 0);
        prefs::library(s);
        s.edit.choice.kind = kinds::MIXER;
    }),
    ("library-swap", |s| {
        guide::ready_scene(s, 0);
        prefs::swap(s, 2);
    }),
    ("screen-settings", |s| {
        guide::ready_scene(s, 0);
        layout::select(s, layout::NONE);
    }),
    ("free-space", |s| {
        guide::ready_scene(s, 0);
        layout::remove(s, 3);
    }),
    ("empty", |s| {
        s.panel = 2;
        s.layouts[0].clear();
    }),
    ("chart-extra", |s| layout::extra_scene(s, 64)),
    ("chart-extra2", |s| layout::extra_scene(s, 70)),
    ("charts", layout::chart_scene),
    ("faces", layout::faces_scene),
    ("chart-guides", thresholds::chart_guides_scene),
    ("chart-targets", thresholds::chart_target_scene),
    ("chart-thresholds", thresholds::chart_scene),
    ("custom-chart", |s| charts::panel::scene(s, false)),
    ("chart-picker", |s| charts::panel::scene(s, true)),
    ("charts-library", |s| {
        layout::chart_scene(s);
        prefs::library(s);
        s.edit.category = library::CHARTS;
    }),
    ("dice", layout::dice_scene),
    ("touch", layout::touch_scene),
    ("drinks", layout::drinks_scene),
    ("dice-menu", |s| {
        layout::dice_scene(s);
        s.keyboard_menu
            .step(rune_kit::ComboboxEvent::Toggle { current: None });
    }),
    ("stock-menu", |s| {
        layout::work_scene(s);
        layout::select(s, 0);
        s.work.set(s.layouts[0][0].id, "NVO,MSFT".into(), 0);
        s.lookup
            .menu
            .step(rune_kit::ComboboxEvent::Toggle { current: None });
    }),
    ("stocks", |s| {
        layout::work_scene(s);
        layout::select(s, 0)
    }),
    ("sensor-menu", |s| {
        s.panel = 2;
        s.layouts[0] = layout::preset(0, &DEFAULT, true);
        layout::select(s, 0);
        s.sensors[0].step(rune_kit::ComboboxEvent::Toggle { current: None });
    }),
    ("drive-menu", |s| {
        layout::drive_scene(s);
        s.keyboard_menu
            .step(rune_kit::ComboboxEvent::Toggle { current: None });
    }),
    ("sensors", |s| {
        s.panel = 2;
        s.layouts[0] = layout::preset(0, &DEFAULT, true);
        s.options.sensors[0] = [3, 0];
        layout::select(s, 0)
    }),
    ("thresholds", thresholds::scene),
    ("sensors-count", layout::sensors_scene),
    ("widget-style", layout::style_scene),
    ("clock", |s| {
        s.panel = 2;
        layout::select(s, 2);
    }),
    ("menu", |s| {
        s.panel = 2;
        layout::menu_scene(s);
    }),
    ("tools", |s| {
        prefs::library(s);
        s.edit.category = library::CONTROLS;
    }),
    ("library-tags", |s| {
        layout::chart_scene(s);
        prefs::library(s);
        library::show(s, library::UNIFI);
        s.edit.choice.kind = kinds::UNIFI_CAMERAS;
    }),
    ("library", |s| {
        prefs::library(s);
    }),
    ("card", |s| {
        s.panel = 2;
        layout::select(s, 4);
        if let Some(r) = s.layouts[0].get_mut(4) {
            r.style = 1;
        }
    }),
    ("audio", |s| {
        s.panel = 2;
        layout::select(s, 4);
    }),
    ("theme", |s| s.panel = 1),
    ("wallpaper", |s| {
        s.panel = 1;
        s.tools
            .assign(extras::WALLPAPER, 21, vec!["newgrid.png".into()]);
        s.options.ground = 1;
    }),
    ("motion-wallpaper", |s| {
        s.panel = 1;
        s.tools
            .assign(extras::WALLPAPER, 21, vec!["target/seek-check.mp4".into()]);
        s.options.ground = 1;
    }),
    ("setup", |s| s.panel = SETUP),
    ("light", |s| {
        s.panel = 1;
        s.options.colors = options::LIGHT;
    }),
    ("palette", commands::open),
    ("first", |s| {
        s.access.tips = 0;
        refresh(s, rune::displays())
    }),
    ("viewer", |s| s.access.viewer = true),
    ("notice", |s| s.notices.demo()),
    ("notice-open", |s| s.notices.demo_open()),
    ("prefs-shortcuts", shortcuts::open),
    ("prefs-shortcuts-bound", |s| {
        shortcuts::open(s);
        s.commands.edit = Some(commands::Edit {
            slot: commands::Slot::Action(2),
            keys: Some((2, 68)),
            unfit: false,
        })
    }),
    ("prefs-shortcuts-search", |s| {
        shortcuts::open(s);
        s.setup.keys[1] = (3, 37);
        s.commands.search = rune::TextEdit::new("screen")
    }),
    ("prefs-shortcuts-nothing", |s| {
        shortcuts::open(s);
        s.commands.search = rune::TextEdit::new("ctrl banana")
    }),
    ("prefs-shortcuts-light", |s| {
        shortcuts::open(s);
        s.commands.tab = 1;
        s.setup.keys[1] = (3, 37);
        s.options.colors = options::LIGHT
    }),
    ("guide-display", |s| guide::scene(s, guide::Step::Display)),
    ("guide-widgets", |s| guide::scene(s, guide::Step::Widgets)),
    ("automation", automation::scene),
    ("auto-scenes", |s| {
        automation::scene(s);
        s.scenes.open = Some(0)
    }),
    ("auto-night", |s| {
        automation::scene(s);
        s.scenes.open = Some(2)
    }),
    ("auto-sensor", |s| {
        automation::scene(s);
        s.scenes.open = Some(3)
    }),
    ("auto-new", |s| {
        automation::scene(s);
        scenes::add(s)
    }),
    ("others", others::scenes::all),
    ("others-one", others::scenes::one),
    ("others-trying", others::scenes::trying),
    ("others-offline", others::scenes::offline),
    ("backup", backup_ui::scenes::several),
    ("backup-one", backup_ui::scenes::one),
    ("backup-screens", backup_ui::scenes::some),
    ("backup-none", backup_ui::scenes::none),
    ("backup-damaged", backup_ui::scenes::damaged),
    ("backup-not-saved", backup_ui::scenes::not_saved),
    ("backup-added", backup_ui::scenes::added),
    ("backup-open", backup_ui::scenes::open),
    ("backup-open-screens", backup_ui::scenes::open_screens),
    ("backup-replace", backup_ui::scenes::replace),
    ("backup-older", backup_ui::scenes::older),
    ("backup-bad", backup_ui::scenes::bad),
    ("backup-newer", backup_ui::scenes::newer),
    ("connections", connections::scenes::list),
    ("connections-empty", connections::scenes::empty),
    ("connections-add", connections::scenes::add),
    ("connections-nothing", connections::scenes::nothing),
    ("connections-refused", connections::scenes::refused),
    ("connections-twitch", connections::scenes::code),
    ("connections-unifi", connections::scenes::console),
    ("connections-instead", connections::scenes::instead),
    ("connections-overlay", connections::scenes::overlay_off),
    ("connections-remove", connections::scenes::removing),
    ("obs-settings", |s| links::setup_scene(s, links::OBS)),
    ("lights-settings", |s| links::setup_scene(s, links::LIGHTS)),
    ("music-suggest", ytm::suggest_scene),
    ("music-albums", ytm::found_scene),
    ("empty", |s| {
        s.panel = 2;
        s.layouts[0].clear();
        layout::select(s, 0)
    }),
    ("startup", |s| {
        s.panel = PREFS;
        s.options.colors = options::DARK;
    }),
    ("prefs", |s| {
        s.panel = PREFS;
        s.options.colors = options::LIGHT;
    }),
    ("essentials", |s| {
        prefs::library(s);
        s.edit.category = library::COMPUTER;
    }),
    ("prefs-log", log_scene),
    ("prefs-log-tall", |s| {
        log_scene(s);
        s.support.deselect();
        s.support.page.tall = Some(900.);
    }),
    ("prefs-log-short", |s| {
        log_scene(s);
        s.support.page.tall = Some(0.);
    }),
    ("prefs-log-lines-folded", |s| {
        log_scene(s);
        s.support.page.lines_folded = true;
    }),
    ("prefs-log-light", |s| {
        log_scene(s);
        s.options.colors = options::LIGHT;
        s.support.copied = Some(support::Told::now(support::What::Log, 61));
    }),
    ("prefs-log-folded", |s| {
        log_scene(s);
        s.support.page.folded = true;
        s.support.copied = s.support.selected().map(|line| {
            let what = support::What::Line(line.number);
            support::Told::now(what, 1)
        });
    }),
    ("prefs-report", |s| {
        log_scene(s);
        s.support.report = true;
    }),
    ("prefs-about", about_scene),
    ("prefs-licenses", |s| {
        about_scene(s);
        licenses::show(s, licenses::SAMPLE)
    }),
    ("prefs-updates", updates_scene),
    ("prefs-updates-current", |s| {
        updates_scene(s);
        s.release.step = release::Step::Current;
    }),
    ("prefs-updates-waiting", |s| {
        updates_scene(s);
        s.release.step = release::Step::Waiting(sample_release().version);
    }),
    ("prefs-updates-offline", |s| {
        updates_scene(s);
        s.release.step = release::Step::Failed(release::Fault::Unreachable);
    }),
    ("prefs-updates-read-only", |s| {
        updates_scene(s);
        s.release.blocked = Some(sample_release());
        s.release.step = release::Step::Failed(release::Fault::ReadOnly);
    }),
    ("prefs-updates-loading", |s| {
        updates_scene(s);
        s.release.step = release::Step::Loading(sample_release());
        s.release.progress = 17. / 38.;
    }),
    ("prefs-updates-failed", |s| {
        updates_scene(s);
        s.release.step = release::Step::Failed(release::Fault::Damaged);
    }),
    ("prefs-updates-taken-back", |s| {
        updates_scene(s);
        s.release.step = release::Step::Failed(release::Fault::TakenBack);
        s.release.failed_version = Some("0.2.0".into());
    }),
    ("prefs-updates-nightly", |s| {
        updates_scene(s);
        s.release.ask = Some(release::Ask::Nightly);
    }),
    ("prefs-updates-stable", |s| {
        updates_scene(s);
        s.release.choice.channel = release::Channel::Nightly;
        s.release.stable = Some(sample_release());
        s.release.ask = Some(release::Ask::Stable);
    }),
    ("prefs-log-search", |s| {
        s.support.search = rune::TextEdit::new(r"display \d|\bsong\b");
        s.support.mode = support::Mode::Highlight;
        s.support.regex = true;
        log_scene(s);
        s.support.step(false);
    }),
    ("drive", layout::drive_scene),
    ("work", |s| {
        prefs::library(s);
        s.edit.category = library::DEVELOPERS;
    }),
    ("work-settings", layout::work_scene),
    ("macro-settings", folder::macro_settings_scene),
    ("timer-settings", timers::settings_scene),
    ("twitch-chat-settings", twitch::chat_settings),
    ("twitch-question-settings", twitch::question_settings),
    ("rain-settings", rain::settings),
    ("power-settings", power::settings_scene),
    ("power-settings-own", power::own_settings_scene),
    ("power-settings-outside", power::outside_settings_scene),
    ("lag-settings", lag::settings_scene),
    ("race-settings", race::settings_scene),
    ("own-settings", own::settings_scene),
    ("own-start", own::start_scene),
    ("agents-settings", agents::settings_scene),
    ("stack-settings", |s| {
        stacks::scene(s);
        layout::select(s, 1);
    }),
    ("stack-library", |s| {
        stacks::scene(s);
        prefs::beside(s, 0);
        s.edit.choice.kind = kinds::CLOCK;
    }),
    ("house-settings", house::settings_scene),
    ("messages-settings", messages::settings_scene),
    ("day-settings", day::settings_scene),
    ("unifi-people-settings", unifi::people_settings),
    ("unifi-port-settings", unifi::port_settings),
    ("unifi-guest-settings", unifi::guest_settings),
    ("compact", layout::network_scene),
    ("showcase", layout::instruments_scene),
    ("themes", themes::page_scene),
    ("prefs-savers", strip::page_scene),
    ("aurora", |s| themes::dress(s, "aurora")),
    ("blocks", |s| themes::dress(s, "blocks")),
    ("earthrise", |s| themes::dress(s, "earthrise")),
    ("horizon", |s| themes::dress(s, "horizon")),
    ("star-chart", |s| themes::dress(s, "star-chart")),
    ("departures", |s| themes::dress(s, "departures")),
    ("instrument", |s| themes::dress(s, "instrument")),
    ("pixel", |s| themes::dress(s, "pixel")),
    ("cassette", |s| themes::dress(s, "cassette")),
    ("night-market", |s| themes::dress(s, "night-market")),
    ("night-drive", |s| themes::dress(s, "night-drive")),
    ("neptune", |s| themes::dress(s, "neptune")),
    ("more", |s| {
        prefs::library(s);
        s.edit.category = library::TIME;
    }),
];

/// On the display.
pub const DISPLAY: &[Scene] = &[
    ("tasks-list", |s| tasks::scene(s, 0)),
    ("tasks-apps", |s| tasks::scene(s, 1)),
    ("tasks-share", |s| tasks::scene(s, 2)),
    ("tasks-blocks", |s| tasks::scene(s, 3)),
    ("tasks-small", |s| tasks::scene(s, 4)),
    ("tasks-least", |s| tasks::scene(s, 5)),
    ("twitch-watching", twitch::watching),
    ("twitch-streaming", twitch::streaming),
    ("twitch-touched", twitch::touched),
    ("twitch-waiting", twitch::waiting),
    ("twitch-small", twitch::small),
    ("twitch-picking", twitch::picking),
    ("twitch-chats", twitch::chats),
    ("twitch-choosing", twitch::choosing),
    ("twitch-writing", twitch::writing),
    ("rain", rain::whole),
    ("rain-asked", rain::asked),
    ("rain-sizes", rain::sizes),
    ("rain-wet", rain::wet),
    ("rain-dry", rain::dry),
    ("rain-silent", rain::silent),
    ("rain-soon", rain::soon),
    ("rain-no-place", rain::no_place),
    ("rain-telling", rain::telling),
    ("power", power::whole),
    ("power-sizes", power::sizes),
    ("power-asked", power::asked),
    ("power-far", power::far),
    ("power-low", power::low),
    ("power-below", power::below),
    ("power-typed", power::typed),
    ("power-outside", power::outside),
    ("power-silent", power::silent),
    ("power-soon", power::soon),
    ("power-no-place", power::no_place),
    ("power-telling", power::telling),
    ("lag", lag::whole),
    ("lag-hour", lag::hour),
    ("lag-sizes", lag::sizes),
    ("lag-hour-sizes", lag::hour_sizes),
    ("lag-fine", lag::fine),
    ("lag-home", lag::home),
    ("lag-vpn", lag::vpn),
    ("lag-quiet", lag::quiet),
    ("lag-offline", lag::offline),
    ("lag-helpless", lag::helpless),
    ("lag-soon", lag::soon),
    ("own", own::whole),
    ("own-graphs", own::graphs),
    ("own-rings", own::rings),
    ("own-numbers", own::numbers),
    ("own-texts", own::texts),
    ("own-turned", own::turned),
    ("own-empty", own::empty),
    ("own-refused", own::refused),
    ("own-old", own::old),
    ("race", race::whole),
    ("race-tyres", race::tyres),
    ("race-sizes", race::sizes),
    ("race-tyre-sizes", race::tyre_sizes),
    ("race-slower", race::slower),
    ("race-first", race::first),
    ("race-waiting", race::waiting),
    ("race-taken", race::taken),
    ("agents", agents::busy),
    ("agents-open", agents::opened),
    ("agents-small", agents::small),
    ("agents-long", agents::long),
    ("agents-new", agents::unset),
    ("house", house::whole),
    ("house-heat", house::heat),
    ("house-door", house::door),
    ("house-small", house::small),
    ("house-new", house::unset),
    ("messages", messages::whole),
    ("messages-quiet", messages::quiet),
    ("messages-small", messages::small),
    ("messages-long", messages::long),
    ("messages-empty", messages::empty),
    ("messages-off", messages::off),
    ("messages-refused", messages::refused),
    ("messages-missing", messages::missing),
    ("messages-unread", messages::unread),
    ("messages-lost", messages::lost),
    ("day", day::whole),
    ("day-chosen", day::chosen),
    ("day-yesterday", day::yesterday),
    ("day-small", day::small),
    ("day-small-chosen", day::small_chosen),
    ("day-long", day::long),
    ("day-empty", day::empty),
    ("day-off", day::off),
    ("day-missing", day::missing),
    ("unifi-network", unifi::network),
    ("unifi-network-soon", unifi::network_soon),
    ("unifi-open-soon", unifi::open_soon),
    ("unifi-home-soon", unifi::home_soon),
    ("unifi-small-soon", unifi::small_soon),
    ("twitch-soon", twitch::soon),
    ("twitch-lost", |s| {
        twitch::watching(s);
        s.links.lock().unwrap().twitch.state = "lost".into();
    }),
    ("unifi-lost", |s| {
        unifi::network(s);
        s.links.lock().unwrap().unifi.state = "lost".into();
    }),
    ("unifi-home-lost", |s| {
        unifi::home(s);
        s.links.lock().unwrap().unifi.state = "lost".into();
    }),
    ("unifi-network-open", unifi::network_open),
    ("unifi-network-more", unifi::network_more),
    ("unifi-trouble", unifi::trouble),
    ("unifi-home", unifi::home),
    ("unifi-home-open", unifi::home_open),
    ("unifi-urgent", unifi::urgent),
    ("unifi-ringing", unifi::ringing),
    ("unifi-small", unifi::small),
    ("unifi-internet-sizes", unifi::internet_sizes),
    ("unifi-quiet", unifi::quiet),
    ("unifi-devices", unifi::devices),
    ("unifi-homelab", unifi::homelab),
    ("unifi-devices-more", unifi::devices_more),
    ("show", shows::scene),
    ("aurora", |s| themes::dress(s, "aurora")),
    ("blocks", |s| themes::dress(s, "blocks")),
    ("earthrise", |s| themes::dress(s, "earthrise")),
    ("horizon", |s| themes::dress(s, "horizon")),
    ("star-chart", |s| themes::dress(s, "star-chart")),
    ("departures", |s| themes::dress(s, "departures")),
    ("instrument", |s| themes::dress(s, "instrument")),
    ("pixel", |s| themes::dress(s, "pixel")),
    ("cassette", |s| themes::dress(s, "cassette")),
    ("night-market", |s| themes::dress(s, "night-market")),
    ("night-drive", |s| themes::dress(s, "night-drive")),
    ("neptune", |s| themes::dress(s, "neptune")),
    ("ring-guides", thresholds::ring_guides_scene),
    ("ring-targets", thresholds::target_scene),
    ("ring-bands", thresholds::ring_scene),
    ("thresholds", thresholds::scene),
    ("sensors-count", layout::sensors_scene),
    ("widget-style", layout::style_scene),
    ("gauge-sizes", layout::gauge_sizes_scene),
    ("discord-person", voice::person_scene),
    ("discord-settings", voice::settings_scene),
    ("macro", folder::macro_scene),
    ("daily", timers::scene),
    ("ringing", timers::ringing_scene),
    ("links", links::scene),
    ("links-unset", links::unset_scene),
    ("meeting", calendar::alert_scene),
    ("needs", needs_scene),
    ("stack", stacks::scene),
    ("stack-timer", stacks::timer_scene),
    ("stack-touch", |s| {
        stacks::scene(s);
        layout::touch::begin(s);
        s.edit.selected = 1
    }),
    ("needs-door", needs_door_scene),
    ("needs-long", |s| {
        needs_scene(s);
        let page = s.layouts.clone();
        agents::long(s);
        s.layouts = page;
        s.strip.left = true
    }),
    ("game-history", game::history_scene),
    ("ready-gaming", |s| guide::ready_scene(s, 0)),
    ("last-game", |s| {
        game::history_scene(s);
        guide::ready_scene(s, 0)
    }),
    ("ready-work", |s| guide::ready_scene(s, 1)),
    ("ready-music", |s| guide::ready_scene(s, 2)),
    ("ready-tasks", |s| guide::ready_scene(s, 4)),
    ("ready-streaming", |s| guide::ready_scene(s, 3)),
    ("lyrics-widget", ytm::lines::scene),
    ("strip-dots", strip::dots_scene),
    ("strip-clock", strip::clock_scene),
    ("saver-koi", |s| strip::saver_scene(s, strip::Saver::Koi)),
    ("saver-starlings", |s| {
        strip::saver_scene(s, strip::Saver::Starlings)
    }),
    ("saver-lighthouse", |s| {
        strip::saver_scene(s, strip::Saver::Lighthouse)
    }),
    ("saver-lava", |s| strip::saver_scene(s, strip::Saver::Lava)),
    ("saver-cat", |s| strip::saver_scene(s, strip::Saver::Cat)),
    ("music-widget", ytm::widget_scene),
    ("music-sizes", ytm::widget_sizes),
    ("voice-call", voice::call_scene),
    ("voice-idle", voice::idle_scene),
    ("voice-connect", voice::connect_scene),
    ("touch-edit", layout::touch::scene),
    ("touch-add", |s| {
        layout::touch::pick_scene(s, None);
        s.layouts[s.page].truncate(1)
    }),
    ("touch-swap", |s| layout::touch::pick_scene(s, Some(1))),
    ("quick", quick::scene),
    ("folder", |s| {
        layout::wide_folder_scene(s);
        s.folder.open = Some(s.layouts[0][0].id);
    }),
];
