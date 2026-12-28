use super::*;

/// Sixty pictures per second for anything that moves in the window.
pub const FRAME: Duration = Duration::from_micros(16_600);

/// What is left to wait since the last picture. A small rest is not worth another round.
pub fn pause(last: Option<Instant>, gap: Duration) -> Option<Duration> {
    let left = gap.checked_sub(last?.elapsed())?;
    (left > Duration::from_millis(2)).then_some(left)
}

#[cfg(any(test, feature = "testing"))]
#[test]
fn movement_is_drawn_sixty_times_a_second() {
    let ago = |ms| Instant::now().checked_sub(Duration::from_millis(ms));
    assert!(pause(None, FRAME).is_none());
    assert!(pause(ago(20), FRAME).is_none());
    assert!(pause(ago(15), FRAME).is_none());
    assert!(pause(ago(0), FRAME).is_some_and(|d| d <= FRAME));
}

pub fn poll(s: &mut Deck, clock: f64, tx: &mut Tx) -> bool {
    s.setup.startup.window.poll(tx);
    let turning = s.arrows.tick(clock, tx);
    #[cfg(debug_assertions)]
    if s.output.is_some()
        && s.tools.clip(901).is_some()
        && std::env::args().any(|a| a == "--check-output")
    {
        let v = s.tools.clip(901).unwrap();
        let _ = fs::write(
            "overlay-check.log",
            format!(
                "overlay {} widget 1 {:?} {:?} widget 2 {:?}",
                s.active,
                v.player.presented_time(),
                v.player.state(),
                s.tools.clip(902).unwrap().player.presented_time()
            ),
        );
        static FIRST: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        if FIRST.get_or_init(Instant::now).elapsed().as_secs_f32() > 8. {
            stop(s);
            tx.close_window();
            return true;
        }
    }
    if s.output.is_some() && !s.setup.utility {
        s.setup.utility = platform::utility_window();
    }
    let folded = flair::settle(s, tx);
    s.identify.poll(tx);
    s.sidebar.poll(tx);
    let setup_changed =
        (!s.access.viewer && (setup::poll(s, tx) | profiles::poll(s, tx))) | notices::poll(s, tx);
    let looked_up = s.lookup.poll(tx) | layout::poll(s, tx);
    let logged = tx.window_visible() && support::poll(s) | backup_ui::settle(s) | others::settle(s);
    s.tools.tick();
    s.work.tick(&s.layouts, s.scenes.wants_meetings());
    #[cfg(debug_assertions)]
    let filmed = shows::poll(s);
    let interval = Duration::from_secs(1);
    let due = s.last.elapsed() >= interval;
    let release_changed = !s.access.viewer
        && !profiles::held()
        && (due || s.panel == UPDATES)
        && match s.release.poll(Local::now().timestamp()) {
            Some(release::Event::Restart) => {
                release_ui::restart(s, tx);
                true
            }
            Some(release::Event::Changed) => true,
            None => false,
        };
    if due {
        #[cfg(debug_assertions)]
        if std::env::var_os("MARGO_PLAYBACK_CHECK").is_some() {
            use std::io::Write;

            static SAMPLES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            if s.layouts[s.page].iter().any(|r| r.kind == kinds::IMAGE)
                && SAMPLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 10
                && let Ok(mut f) = fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open("target/playback-status.log")
            {
                for r in &s.layouts[s.page] {
                    if let Some(v) = s.tools.clip(r.id) {
                        let _ = writeln!(
                            f,
                            "{} {} {:?} {:?} {}",
                            r.id,
                            v.player.time(),
                            v.player.presented_time(),
                            v.player.state(),
                            v.player.is_seeking()
                        );
                    }
                }
            }
        }
        s.data = collect();
        if s.output.is_some() {
            refresh(s, rune::displays());
        }
        s.sys.refresh_cpu_usage();
        s.sys.refresh_memory();
        s.history.rotate_left(1);
        s.history[23] = s.sys.global_cpu_usage();
        instruments::History::sample(s);
        #[cfg(debug_assertions)]
        shows::follow(s);
        music::poll(s);
        s.last = Instant::now();
        instruments::rollover(s);
        timers::tick(s);
        rain::watch(s, tx.window_visible());
        power::watch(s, tx.window_visible());
        lag::watch(s, tx.window_visible());
        race::watch(s, tx.window_visible());
        own::watch(s, tx.window_visible());
        work::watch(s, tx.window_visible());
        strip::watch(s);
        clipboard::watch(s);
        logo::follow(s);
        game::watch(s);
        links::watch(s, tx.window_visible());
        connections::settle(s);
        agents::watch(s);
        stacks::watch(s);
        messages::watch(s);
        day::watch(s, strip::idle);
        battery::watch(s);
        tasks::watch(s);
        let window = tx.window_visible() && (platform::in_front() || !s.active);
        devices::wake(s, window);
        scenes::tick(s);
        if s.active {
            if let Some(error) = s.output.as_ref().and_then(|o| o.failure()) {
                margo_log::error("displays", format!("The display stopped drawing: {error}"));
                hide_output(s);
                s.status = t!("window-display-unavailable").into();
            } else {
                sync(s)
            }
        }
    }
    #[cfg(debug_assertions)]
    if filmed {
        tx.wake_after(FRAME);
        return true;
    }
    let changed = turning || setup_changed || looked_up || logged || folded || release_changed;
    // Behind other windows, while the display shows it all, a look now and then is enough.
    let watched = tx.window_visible() && (platform::in_front() || !s.active);
    let due = due && (watched || pause(s.looked, IDLE).is_none());
    if due {
        s.looked = Some(Instant::now())
    }
    let pace = moving(s);
    // The display moves by itself. It only has to hear when something starts.
    let news = s.music_delay.load(std::sync::atomic::Ordering::Relaxed) != 0;
    if s.active
        && (pace.is_some() || news)
        && pause(s.nudged, NUDGE).is_none()
        && let Some(output) = &s.output
    {
        s.nudged = Some(Instant::now());
        output.update_if(|_, tx| {
            tx.wake_after(Duration::ZERO);
            false
        });
    }
    if let Some(gap) = pace {
        // This window rests while nobody sees it. While another program is in use, or the
        // window is hidden, the display alone moves.
        if !watched {
            tx.wake_after(NUDGE);
            return due || changed;
        }
        // The window mirrors the pictures of a video, the display plays it by itself.
        if s.tools.playing() {
            s.tools.reflect();
            tx.wake_after(FRAME);
        }
        // Fast displays ask more often than there is something new to see.
        if let Some(left) = pause(s.painted, gap)
            && !due
        {
            tx.wake_after(left);
            return changed;
        }
        s.painted = Some(Instant::now());
        tx.wake_after(gap);
        tx.instant();
        return true;
    }
    if news {
        tx.wake_after(NUDGE);
    }
    // New values start to move when they are drawn, after this poll.
    if due || s.last.elapsed() < Duration::from_millis(48) {
        tx.wake_after(Duration::from_millis(16))
    }
    tx.wake_after(interval.saturating_sub(s.last.elapsed()));
    changed || due
}

/// How often the main window shows new values while another program is in use.
pub const IDLE: Duration = Duration::from_secs(5);
/// How often the display hears that something moves.
pub const NUDGE: Duration = Duration::from_millis(100);

/// How soon to build the screen again for what moves on it. Nothing while all is at rest. Charts
/// and numbers move without it.
pub fn moving(s: &mut Deck) -> Option<Duration> {
    let smooth = s.rolls.active() || flair::wiping();
    // Nothing moves behind the clock or the screensaver of a dimmed display.
    if smooth && !s.strip.still() {
        Some(FRAME)
    } else if smooth || s.tools.running.is_some() || s.tools.playing() {
        Some(Duration::from_millis(100))
    } else {
        None
    }
}

/// How often the display looks for news of music, voice, links and races, in milliseconds. Zero
/// leaves it to the update each second.
pub fn news(s: &Deck) -> u8 {
    if s.access.viewer {
        return 0;
    }
    let delays = [
        ytm::frame_delay(&s.ytm),
        voice::frame_delay(s),
        links::frame_delay(s),
        race::frame_delay(s),
    ];
    delays.into_iter().filter(|d| *d > 0).min().unwrap_or(0)
}

/// Takes what music, voice, links and races have to tell. Says whether there is something to draw.
pub fn hear(s: &mut Deck) -> bool {
    let news = s.ytm.tick()
        | s.voice.tick()
        | s.links.lock().unwrap().tick()
        | s.race.lock().unwrap().tick();
    s.ytm.hush(s.voice.hushes());
    news | ytm::moves(&mut s.ytm)
}

/// Moves the display at the rate of its monitor, and not at all while nothing moves.
pub fn overlay_poll(s: &mut Deck, _: f64, tx: &mut Tx) -> bool {
    let folded = flair::settle(s, tx);
    let news = news(s);
    let wait = |gap: Duration| {
        if gap <= FRAME {
            themes::motion::step()
        } else {
            gap
        }
    };
    let gaps = [
        moving(s),
        (news > 0).then(|| Duration::from_millis(news as u64)),
    ];
    let Some(gap) = gaps.into_iter().flatten().map(wait).min() else {
        return folded;
    };
    if let Some(left) = pause(s.painted, gap) {
        tx.wake_after(left);
        return folded;
    }
    s.painted = Some(Instant::now());
    // While a theme moves, its next picture asks here again. One picture then shows both.
    let rest = if themes::motion::beating() {
        gap.max(themes::motion::step() * 3)
    } else {
        gap
    };
    let heard = news > 0 && hear(s);
    tx.wake_after(rest);
    if !heard && moving(s).is_none() {
        return folded;
    }
    tx.instant();
    true
}

pub fn screen(s: &Deck, w: f32, h: f32, preview: bool) -> El {
    dashboard::draw(s, w, h, preview)
}

/// Everything on the touch display, with what may cover it.
pub fn overlay(s: &Deck, cx: &mut Cx<Deck>) -> El {
    themes::motion::enter(themes::motion::Place::Display, s.chart_settings.still);
    let (page, whole) = overlay_page(s, cx);
    let (w, h) = cx.window_size();
    let over = [
        voice::messages(s, w, h),
        strip::shade(s, w, h),
        needs::show(s, waits::all(s, whole), w, h),
    ];
    let hidden = over.iter().any(Option::is_some) || s.quick.open || s.folder.open.is_some();
    let cover = if whole {
        agents::Cover::Page
    } else if hidden {
        agents::Cover::Over
    } else {
        agents::Cover::Nothing
    };
    s.agents.lock().unwrap().cover(cover);
    s.messages.lock().unwrap().cover(whole);
    el().size(w, h)
        .child(page.absolute(0., 0.))
        .children(over.into_iter().flatten())
}

/// The screen, or a page that takes its place. Says whether it is such a page.
pub fn overlay_page(s: &Deck, cx: &mut Cx<Deck>) -> (El, bool) {
    let delay = news(s);
    if s.music_delay
        .swap(delay, std::sync::atomic::Ordering::Relaxed)
        != delay
        && let Some(c) = &s.controller
    {
        c.update(|_, tx| tx.wake_after(Duration::from_millis(1)));
    }

    let (w, h) = cx.window_size();
    cx.focus_ring(2., 2., controls::focus_color(false));
    if s.access.viewer {
        let screen = screen(s, w, h, false).inert();
        return (swipe_gesture(screen, layout::unit(w, h), |_| {}), false);
    }
    if let Some(page) = whole_page(s, w, h) {
        return (page, true);
    }
    let screen = el()
        .size(w, h)
        .child(folder::layer(s, screen(s, w, h, false), w, h))
        .children(quick::edge(s, w, h))
        .children(quick::draw(s, w, h));
    (screen, false)
}

/// A page that takes the place of the widgets.
fn whole_page(s: &Deck, w: f32, h: f32) -> Option<El> {
    if s.ytm.open {
        return Some(ytm::shell(s, w, h));
    }
    if s.voice.open {
        return Some(voice::screen(s, w, h));
    }
    if let Some(page) = twitch::screen(s, w, h) {
        return Some(page);
    }
    if s.music.open {
        return Some(music::player(s, w, h));
    }
    layout::touch::active(s).then(|| layout::touch::view(s, w, h))
}

pub fn shortcuts(s: &mut Deck, ev: &rune::KeyEvent, tx: &mut Tx) -> bool {
    if s.access.viewer || tx.key_repeat() && !s.commands.open() {
        return false;
    }
    if s.commands.open() {
        return commands::key(s, ev, tx);
    }
    if s.commands.edit.is_some() {
        return shortcuts::key(s, ev);
    }
    if s.custom.open || s.remove.is_some() || s.sidebar.rename.is_some() {
        return false;
    }
    if s.backup.open.is_some() {
        return false;
    }
    if s.edit.menu_open()
        || s.profiles.editing()
        || s.lookup.menu.is_open()
        || s.motion_menu.is_open()
        || s.font_menu.is_open()
        || s.keyboard_menu.is_open()
        || s.sensors.iter().any(rune_kit::ComboboxState::is_open)
        || s.home_menus.iter().any(rune_kit::ComboboxState::is_open)
    {
        return false;
    }
    if folder::capture(s, ev) {
        return true;
    }
    #[cfg(not(windows))]
    if setup::local(s, ev) {
        return true;
    }
    let searching = s.finder.on(s.panel);
    if s.panel == PROFILES && !searching && profiles::editor_key(s, ev) {
        return ev.key == rune::Key::Escape;
    }
    if commands::dispatch(s, ev, tx) {
        return true;
    }
    let search = prefs::is_open(s) && ev.key == rune::Key::Command('f');
    if search {
        tx.focus("prefs-search", true)
    }
    search
}

pub fn remove_screen(s: &mut Deck) {
    let Some(p) = s.remove.take() else { return };
    if s.layouts.len() < 2 || p >= s.layouts.len() {
        return;
    }
    access::audit(s, "remove screen", s.names[p]);
    s.layouts.remove(p);
    let id = s.names.remove(p);
    s.looks.remove(&id);
    s.sidebar.titles.remove(p);
    s.edit.renew();
    s.screen_hover = None;
    s.swipe = Swipe::new(s.layouts.len());
    let next = if s.page > p {
        s.page - 1
    } else {
        s.page.min(s.layouts.len() - 1)
    };
    s.panel = next + 2;
    select_page(s, next);
    save(s);
    scenes::follow_screens(s, |page| match page.cmp(&p) {
        std::cmp::Ordering::Less => Some(page),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(page - 1),
    });
    if s.status.is_empty() {
        s.status = notices::done(t!("screens-removed"))
    }
}

pub fn view(s: &Deck, cx: &mut Cx<Deck>) -> El {
    themes::motion::enter(themes::motion::Place::Window, s.chart_settings.still);
    let size = cx.window_size();
    // The view can run more than once before a new zoom counts. The size is then the same.
    if s.zoomed.get().0 != size {
        s.zoomed.set((size, s.zoom.get()))
    }
    let zoom = window_memory::zoom(size, s.zoomed.get().1);
    s.zoom.set(zoom);
    cx.zoom(zoom);
    if s.ytm.open || s.voice.open {
        return overlay(s, cx);
    }
    let light = match s.options.colors {
        options::LIGHT => true,
        options::SYSTEM => !cx.system_dark(),
        _ => false,
    };
    cx.press_on_return();
    cx.focus_ring(2., 2., controls::focus_color(light));
    cx.disabled_cursor(rune::Cursor::NotAllowed);
    logo::seen(cx.system_dark());
    if s.support.graphics.get().is_none()
        && let Some(info) = cx.gpu_adapter_info()
    {
        let _ = s.support.graphics.set(format!(
            "{} ({:?}, {})",
            info.name, info.backend, info.driver_info
        ));
    }
    let (ww, hh) = cx.window_size();
    if s.access.viewer || s.guide.is_some() {
        LIGHT.set(light);
    }
    if s.access.viewer {
        return appearance::resize_frame(access::view(s, ww, hh), cx.is_maximized());
    }
    if let Some(step) = s.guide {
        return appearance::resize_frame(
            guide::view(s, step, &controls::kit(light), ww, hh),
            cx.is_maximized(),
        );
    }
    let wide = cx.is_maximized();
    // The old colors stay for a moment, and the new ones spread over them.
    let old = flair::wiped(flair::Part::Window, (0, 0), light as usize).map(|(old, t)| {
        let old = window(s, old == 1, ww, hh, wide);
        flair::over(flair::Part::Window, old, [ww, hh], t)
    });
    let new = window(s, light, ww, hh, wide);
    el().size(ww, hh).child(new).children(old)
}

/// The main window in light or dark colors.
pub fn window(s: &Deck, light: bool, ww: f32, hh: f32, wide: bool) -> El {
    LIGHT.set(light);
    let mut kit = controls::kit(light);
    let mut layer = Vec::new();
    let frame = stage::view(s, &kit, ww, hh, &mut layer);
    kit.c.scrim = ink(0.).alpha(if light { 0.4 } else { 0.62 });
    prefs::dialog(s, &kit, ww, hh, &mut layer);
    layout::window(s, &kit, ww, hh, &mut layer);
    kit.c.layer_01 = if light { ink(0.99) } else { ink(0.29) };
    if s.panel == PROFILES {
        profiles::dialog(s, &kit, &mut layer)
    }
    screens::dialog(s, &kit, &mut layer);
    if let Some(p) = s.remove {
        let detail = match s.layouts[p].len() {
            0 => t!("screens-remove-empty").into(),
            n => t!("screens-remove-help", count = n),
        };
        controls::alert(
            "remove",
            t!("screens-remove-question", screen = display_name(s, p)),
            406.,
        )
        .on_close(|s: &mut Deck| s.remove = None)
        .child(
            col()
                .gap(5.)
                .child(body(detail))
                .child(notices::critical(t!("common-no-undo"))),
        )
        .child(
            controls::footer()
                .child(
                    controls::button(t!("common-cancel"))
                        .on_press(|s: &mut Deck| s.remove = None)
                        .build(&kit)
                        .key("cancel-remove")
                        .cursor(rune::Cursor::Pointer),
                )
                .child(
                    controls::button(t!("commands-remove-screen"))
                        .variant(ButtonVariant::Danger)
                        .on_press(remove_screen)
                        .build(&kit)
                        .key("confirm-remove")
                        .cursor(rune::Cursor::Pointer),
                ),
        )
        .build(&kit, &mut layer);
    }
    appearance::dialog(s, &kit, &mut layer);
    let frame = appearance::resize_frame(frame, wide);
    let frame = layout::library_lift(s, frame);
    let frame = layout::menu(s, frame, &kit, &mut layer);
    commands::dialog(s, &kit, &mut layer);
    let layer = layer
        .into_iter()
        .map(controls::popup_motion)
        .collect::<Vec<_>>();
    rune_kit::root(notices::layer(s, frame, ww, hh, &kit), layer)
}

/// What is logged goes to the file from here on.
fn start_log() {
    if let Err(e) = margo_log::open(Path::new(support::FOLDER)) {
        margo_log::warning("app", format!("Cannot write the log to its file: {e}"))
    }
    let system = if cfg!(windows) {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        "Linux"
    };
    let version = margo_version::current();
    margo_log::info("app", format!("Margo {version} starts on {system}"));
}

fn update_probe() -> Option<std::path::PathBuf> {
    let mut args = std::env::args_os().skip(1);
    (args.next()? == "--check-update")
        .then(|| args.next().map(std::path::PathBuf::from))
        .flatten()
}

fn check_update(settings: &Path) -> bool {
    let probe = settings.join(release::DIR).join("check-settings");
    let result = (|| {
        fs::create_dir(&probe)?;
        margo_upgrade::snapshot(settings, &probe)?;
        if matches!(
            margo_upgrade::upgrade(&probe)?,
            margo_upgrade::Found::Newer(_)
        ) {
            return Ok(false);
        }
        settings_readable(&probe)
    })();
    let _ = fs::remove_dir_all(&probe);
    result.unwrap_or(false)
}

fn settings_readable(folder: &Path) -> std::io::Result<bool> {
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            if !settings_readable(&path)? {
                return Ok(false);
            }
        } else if entry.file_name() == "layout.bin" {
            let bytes = fs::read(path)?;
            if !layout_file_ok(&bytes) {
                return Ok(false);
            }
        } else if path.extension().is_some_and(|ext| ext == "json") {
            let bytes = fs::read(path)?;
            if serde_json::from_slice::<serde_json::Value>(&bytes).is_err() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Shows this window when Margo is started again. The window answers by itself, so that a
/// Margo that hangs does not say that all is well.
fn answer_calls(settings: std::path::PathBuf, app: rune::AppHandle<Deck>) {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };

    let asked = Arc::new(AtomicBool::new(false));
    let watch = move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            if !instance::called(&settings) || asked.swap(true, Ordering::Relaxed) {
                continue;
            }
            let (settings, asked, window) = (settings.clone(), asked.clone(), app.clone());
            app.update(move |_, _| {
                match instance::answer(&settings) {
                    Some(token) if !token.is_empty() => window.activate(token),
                    Some(_) => window.open(),
                    None => {}
                }
                asked.store(false, Ordering::Relaxed);
            });
        }
    };
    let _ = std::thread::Builder::new()
        .name("second start".into())
        .spawn(watch);
}

pub fn run() {
    if let Some(settings) = update_probe() {
        std::process::exit(i32::from(!check_update(&settings)));
    }
    margo_log::catch_panics();
    margo_themes_gallery::install();
    if guard::run() {
        return;
    }
    ytm::local_folder();
    startup::use_settings_folder();
    if !guard::aside(std::env::args_os().skip(1)) {
        start_log();
        if let Some(settings) = guard::settings() {
            match margo_upgrade::upgrade(&settings) {
                Ok(margo_upgrade::Found::Newer(_)) => {
                    profiles::hold();
                    margo_log::warning(
                        "app",
                        "The settings are from a newer Margo, saving nothing",
                    );
                }
                Ok(_) => {}
                Err(e) => {
                    profiles::hold();
                    margo_log::error("app", format!("Cannot prepare the settings: {e}"));
                }
            }
        }
    }
    languages::load();
    logo::load();
    FEED.get_or_init(telemetry::start);
    if std::env::args().any(|a| a == "--snap") {
        std::thread::sleep(Duration::from_secs(3));
    }
    let spec: AppSpec<Deck> = AppSpec {
        scenes: previews::WINDOW,
        poll: Some(poll),

        min_size: Some(window_memory::LEAST),
        ..AppSpec::new("Margo", (1280., 800.), init, view)
    };
    #[cfg(debug_assertions)]
    if std::env::args().any(|a| a == "--check-playback") {
        rune::run(AppSpec {
            poll: Some(playback::check),
            ..AppSpec::new("Playback check", (890., 640.), playback::check_scene, view)
        });
        return;
    }
    if std::env::args().any(|a| a == "--output-preview") {
        rune::run(AppSpec {
            scenes: previews::DISPLAY,
            // Live like the display, unless it is only for a picture.
            poll: (!std::env::args().any(|a| a == "--snap")).then_some(poll),
            ..AppSpec::new("Overlay", (2560., 720.), init, overlay)
        });
        return;
    }
    // One window with a scene, without the display, the tray and the rest.
    let alone = cfg!(debug_assertions) && std::env::args().any(|a| a == "--window-preview");
    if alone || std::env::args().any(|a| a == "--snap") {
        rune::run(spec);
        return;
    }
    let mut spec = spec;
    rune::run_windows(move |displays| {
        if let Some(d) = displays.iter().find(|d| d.primary).or(displays.first()) {
            spec.size = window_memory::fitted(spec.size, d.work_area().1, d.scale)
        }
        // The themes in the preview need no more than this on a fast monitor.
        let mut app = App::new(spec).on_key_capture(shortcuts).ambient_fps(60.);
        let mut state = init();
        #[cfg(debug_assertions)]
        if std::env::args().any(|a| a == "--check-output") {
            state = playback::check_scene();
        }
        let mut d = init();
        d.access = state.access.clone();
        d.layouts = state.layouts.clone();
        d.tall = state.tall;
        d.names = state.names.clone();
        d.sidebar.titles = state.sidebar.titles.clone();
        d.looks = state.looks.clone();
        d.tools.media = state.tools.media.clone();
        d.sessions = state.sessions.clone();
        d.work = state.work.clone();
        d.updates = state.updates.clone();
        d.rolls = state.rolls.clone();
        state.identify.app = Some(app.handle());
        d.controller = Some(app.handle());
        #[cfg(not(windows))]
        setup::listen(&mut state, app.handle());
        d.music_delay = state.music_delay.clone();
        d.bells = state.bells.clone();
        d.rain = state.rain.clone();
        d.power = state.power.clone();
        d.lag = state.lag.clone();
        d.race = state.race.clone();
        d.own = state.own.clone();
        d.links = state.links.clone();
        d.agents = state.agents.clone();
        d.messages = state.messages.clone();
        d.day = state.day.clone();
        let handle = app.overlay(
            OverlaySpec::new(OUTPUT_NAME, (1600., 450.), overlay)
                .options(OverlayOptions {
                    prewarm: true,
                    placement: Some(OverlayPlacement::FullScreen),
                    input: OverlayInput::All,
                    level: OverlayLevel::AboveStatus,
                    ..Default::default()
                })
                .poll(overlay_poll),
            d,
        );
        refresh(&mut state, displays.to_vec());
        state.output = Some(handle);
        profiles::initialize(&mut state);
        guide::begin(&mut state);
        let mut changed = None;
        if profiles::held() {
            state.status = notices::check(t!("updates-settings-held"));
        } else if !state.access.viewer
            && !guard::aside(std::env::args_os().skip(1))
            && let (Some(settings), Ok(program)) = (guard::settings(), std::env::current_exe())
        {
            let (release, updated) =
                release::State::open(settings, program, margo_version::repository());
            state.release = release;
            match updated {
                Some(release::Installed::Version(version)) => {
                    state.status = notices::done(t!("updates-installed", version = version))
                }
                Some(release::Installed::Settings { replaced, copy }) => {
                    changed = Some((replaced, copy))
                }
                None if !profiles::broken().is_empty() => {
                    state.status = notices::check(t!("updates-settings-broken"));
                }
                None => {}
            }
        }
        if !state.access.viewer
            && !guard::aside(std::env::args_os().skip(1))
            && let Some(settings) = guard::settings()
        {
            answer_calls(settings, app.handle());
        }
        timers::wake(&state);
        if guard::recovered() {
            state.status = t!("window-restarted").into()
        }
        if !state.access.viewer {
            setup::initialize(&mut state);
        }
        // Undo is only there while everything is as now, so this comes last.
        if let Some((replaced, copy)) = changed {
            backup_ui::after(&mut state, replaced, copy)
        }
        state.setup.pending_output = output::load();
        #[cfg(target_os = "linux")]
        output::restore_soon(&mut state, app.handle());
        #[cfg(not(target_os = "linux"))]
        output::restore(&mut state);
        #[cfg(debug_assertions)]
        if std::env::args().any(|a| a == "--check-output")
            && state
                .displays
                .get(state.selected)
                .is_some_and(|d| d.size == (2560, 720) && !d.primary)
        {
            start(&mut state);
        }

        let hidden = startup::initialize(&mut state, app.handle());
        let saved = state.setup.startup.window.load(displays);
        let controller = WindowSpec::from_app("controller", app.init(move || state))
            .options(
                rune::WindowOptions::default()
                    .borderless(true)
                    .visible(!hidden),
            )
            .on_placement(window_memory::changed)
            .on_close(window_memory::finish)
            .on_quit(window_memory::finish);
        #[cfg(target_os = "linux")]
        let controller = controller.on_window_geometry(window_memory::geometry);
        vec![match saved {
            Some(p) => controller.window_placement(p),
            None => controller,
        }]
    });
}

#[cfg(test)]
mod glide_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn screens_file() -> Vec<u8> {
        let mut bytes = vec![0; 29];
        layout::encode(&init().layouts, &mut bytes);
        bytes
    }

    /// Whether an update may keep good settings with these files among them.
    fn accepted(files: &[(&str, &[u8])]) -> bool {
        let place = std::env::temp_dir().join(format!(
            "margo-check-{}-{}",
            std::process::id(),
            layout::fresh_id()
        ));
        let update = place.join(release::DIR);
        fs::create_dir_all(&update).unwrap();
        fs::create_dir_all(place.join("profiles/7")).unwrap();
        let screens = screens_file();
        let good: [(&str, &[u8]); 3] = [
            ("layout.bin", &screens),
            ("profiles/7/layout.bin", &screens),
            ("profiles.json", b"{}"),
        ];
        for (name, data) in good.iter().chain(files) {
            fs::write(place.join(name), data).unwrap();
        }
        let count = |folder: &Path| fs::read_dir(folder).unwrap().count();
        let before = count(&place);
        let accepted = check_update(&place);
        assert_eq!(count(&place), before, "only the copy may change");
        assert_eq!(count(&update), 0, "the copy goes away");
        fs::remove_dir_all(place).unwrap();
        accepted
    }

    #[test]
    fn an_update_accepts_settings_it_can_read() {
        assert!(accepted(&[]));
        // Put aside by an earlier start, or not part of what a version changes.
        for name in ["layout.bin.broken", "updates.json", "game-history.json"] {
            assert!(accepted(&[(name, b"{")]), "{name}");
        }
    }

    #[test]
    fn an_update_refuses_settings_it_cannot_read() {
        let screens = screens_file();
        let half = &screens[..screens.len() / 2];
        let bad: [(&str, &[u8]); 5] = [
            ("layout.bin", half),
            ("profiles/7/layout.bin", half),
            ("profiles.json", b"{"),
            ("profiles/7/media.json", b"{"),
            ("format.txt", b"9999"),
        ];
        for file in bad {
            assert!(!accepted(&[file]), "{}", file.0);
        }
    }
}
