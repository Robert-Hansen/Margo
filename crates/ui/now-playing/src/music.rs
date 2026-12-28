pub use margo_ui_media::music::*;

use super::*;
use std::{
    sync::{
        Mutex, OnceLock,
        mpsc::{SyncSender, sync_channel},
    },
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
enum Action {
    Read,
    Previous,
    Toggle,
    Next,
    Seek(f64),
}

static CURRENT: Mutex<Option<Track>> = Mutex::new(None);

/// When play or pause was touched, and what it should come to.
static TOUCHED: Mutex<Option<(Instant, bool)>> = Mutex::new(None);

/// How long a player may take to do it. Until then it still tells the old state.
const DELAY: Duration = Duration::from_millis(1500);

/// Do what a key says. Play and pause change at once, and the next reading corrects them.
fn press(s: &mut Deck, action: Action) {
    if matches!(action, Action::Toggle) {
        let playing = !s.music.track.playing;
        s.music.track.playing = playing;
        *TOUCHED.lock().unwrap() = Some((Instant::now(), playing))
    }
    request(action)
}

/// What a player told, unless a touch is newer.
fn settled(mut track: Track, touched: Option<(Instant, bool)>) -> Track {
    if let Some((_, playing)) = touched.filter(|t| t.0.elapsed() < DELAY)
        && !track.title.is_empty()
    {
        track.playing = playing
    }
    track
}

fn request(action: Action) {
    // A film has a song of its own, and must not show or stop the real one.
    if cfg!(any(test, feature = "testing")) || shows::on() {
        return;
    }
    static WORKER: OnceLock<SyncSender<Action>> = OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let (tx, rx) = sync_channel(5);
        std::thread::spawn(move || {
            while let Ok(action) = rx.recv() {
                let track = session(action).unwrap_or_default();
                *CURRENT.lock().unwrap() = Some(track);
            }
        });
        tx
    });
    let _ = worker.try_send(action);
}

/// Whether to ask what plays. `seen` says that the display or the window is in view.
pub fn asks(s: &Deck, seen: bool) -> bool {
    let open = s.layouts.get(s.page);
    seen && open.is_some_and(|list| layout::seen(list).any(|r| r.kind == kinds::NOW_PLAYING))
}

pub fn poll(s: &mut Deck) {
    if !asks(s, s.active || platform::in_front()) {
        return;
    }
    if let Some(track) = CURRENT.lock().unwrap().take() {
        s.music.track = settled(track, *TOUCHED.lock().unwrap())
    }
    request(Action::Read);
}

/// Where the song is now. Many players say it only when something changes, so the time since
/// then is added. A time that makes no sense is left out.
#[cfg(any(windows, test))]
fn along(position: f64, length: f64, since: f64) -> f64 {
    if (0. ..=length).contains(&since) {
        (position + since).min(length)
    } else {
        position
    }
}

/// Seconds since a time of Windows, which counts tenths of a microsecond from the year 1601.
#[cfg(windows)]
fn since(time: i64) -> f64 {
    const TO_1970: f64 = 11_644_473_600.;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0., |now| now.as_secs_f64() + TO_1970 - time as f64 / 1e7)
}

#[cfg(windows)]
fn session(action: Action) -> Option<Track> {
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };

    let manager = Manager::RequestAsync().ok()?.join().ok()?;
    let session = manager.GetCurrentSession().ok()?;
    let timeline = session.GetTimelineProperties().ok();
    let start = timeline
        .as_ref()
        .and_then(|v| v.StartTime().ok())
        .map_or(0, |t| t.Duration);
    let secs = |t: i64| t.saturating_sub(start).max(0) as f64 / 1e7;
    let length = timeline
        .as_ref()
        .and_then(|v| v.EndTime().ok())
        .map_or(0., |t| secs(t.Duration));
    let position = timeline
        .as_ref()
        .and_then(|v| v.Position().ok())
        .map_or(0., |t| secs(t.Duration));
    let command = match action {
        Action::Read => None,
        Action::Toggle => session.TryTogglePlayPauseAsync().ok(),
        Action::Next => session.TrySkipNextAsync().ok(),
        Action::Previous => session.TrySkipPreviousAsync().ok(),
        Action::Seek(f) => session
            .TryChangePlaybackPositionAsync(start.saturating_add((length * f * 1e7) as i64))
            .ok(),
    };
    if let Some(job) = command {
        let _ = job.join();
    }
    let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let info = session.GetPlaybackInfo().ok()?;
    let playing = info.PlaybackStatus().ok() == Some(Status::Playing);
    let told = timeline.as_ref().and_then(|v| v.LastUpdatedTime().ok());
    let position = match told {
        Some(told) if playing => along(position, length, since(told.UniversalTime)),
        _ => position,
    };
    Some(Track {
        title: props.Title().ok()?.to_string(),
        artist: props.Artist().unwrap_or_default().to_string(),
        playing,
        position,
        length,
        seekable: info
            .Controls()
            .and_then(|c| c.IsPlaybackPositionEnabled())
            .unwrap_or(false),
    })
}

#[cfg(target_os = "linux")]
const FIELDS: &str = "{{status}}\t{{position}}\t{{mpris:length}}\t{{title}}\t{{artist}}";

/// Reads one line with the fields above. Both times are millionths of a second.
#[cfg(any(target_os = "linux", test))]
fn told(line: &str) -> Option<Track> {
    let mut fields = line.split('\t');
    let status = fields.next()?;
    let mut time = || Some(fields.next()?.parse::<f64>().unwrap_or(0.) / 1e6);
    let (position, length) = (time()?, time()?);
    Some(Track {
        title: fields.next()?.into(),
        // The line loses its last tab when nobody sings.
        artist: fields.next().unwrap_or_default().into(),
        playing: status == "Playing",
        position,
        length,
        seekable: length > 0.,
    })
}

#[cfg(target_os = "linux")]
fn session(action: Action) -> Option<Track> {
    let run = |args: &[&str]| {
        let out = platform::helper("playerctl").args(args).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    let ask = || run(&["metadata", "--format", FIELDS]).and_then(|line| told(&line));
    if matches!(action, Action::Read) {
        return ask();
    }
    let length = ask().map_or(0., |t| t.length);
    match action {
        Action::Previous => run(&["previous"]),
        Action::Next => run(&["next"]),
        Action::Toggle => run(&["play-pause"]),
        Action::Seek(f) => run(&["position", &(length * f).to_string()]),
        Action::Read => None,
    };
    ask()
}

/// The player to show, with what it plays: the one that is on, or else one that rests. The
/// `last` one goes first, so that it stays after a pause.
#[cfg(any(target_os = "macos", test))]
fn shown(last: usize, ask: impl Fn(usize) -> Option<Track>) -> Option<(usize, Track)> {
    let mut resting = None;
    for i in [last, 1 - last] {
        match ask(i) {
            Some(track) if track.playing => return Some((i, track)),
            Some(track) if resting.is_none() => resting = Some((i, track)),
            _ => {}
        }
    }
    resting
}

/// Only the player that is shown gets the action, as both may be open.
#[cfg(target_os = "macos")]
fn session(action: Action) -> Option<Track> {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    static LAST: AtomicUsize = AtomicUsize::new(0);
    let (player, track) = shown(LAST.load(Relaxed), |i| tell(i, Action::Read))?;
    LAST.store(player, Relaxed);
    if matches!(action, Action::Read) {
        return Some(track);
    }
    tell(player, action)
}

#[cfg(target_os = "macos")]
fn tell(player: usize, action: Action) -> Option<Track> {
    let action = match action {
        Action::Previous => String::from("previous track"),
        Action::Next => "next track".into(),
        Action::Toggle => "playpause".into(),
        Action::Seek(f) => format!("set player position to (duration of current track) * {f}"),
        Action::Read => String::new(),
    };
    // Both use the same words, but Spotify counts the length in milliseconds.
    // Each gets a script of its own, as one that names an app that is not installed does not run
    // at all.
    let (app, unit) = [("Spotify", 1000), ("Music", 1)][player];
    if !mac::runs(app) {
        return None;
    }
    let length = format!("((duration of current track) / {unit})");
    let action = action.replace("(duration of current track)", &length);
    let script = format!(
        "tell application \"{app}\"\nif player state is not stopped then\n{action}\nreturn (name of current track) & tab & (artist of current track) & tab & (player state as text) & tab & player position & tab & {length}\nend if\nend tell"
    );
    let raw = platform::output("osascript", &["-e", &script]);
    let mut fields = raw.trim().split('\t');
    Some(Track {
        title: fields.next()?.into(),
        artist: fields.next()?.into(),
        playing: fields.next()? == "playing",
        // Some languages write 12,5.
        position: fields.next()?.replace(',', ".").parse().ok()?,
        length: fields.next()?.replace(',', ".").parse().ok()?,
        seekable: true,
    })
}

fn launch_youtube() {
    let url = "https://www.youtube.com/";
    let cmd = if cfg!(windows) {
        "explorer.exe"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(cmd).arg(url).spawn();
}

fn stamp(time: f64) -> String {
    let seconds = time.max(0.) as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn controls_row(s: &Deck, u: f32, expanded: bool) -> El {
    let t = &s.music.track;
    let mut keys = row().center().gap(28. * u);
    for (icon, label, key) in [
        ("back", t!("media-previous-track"), Action::Previous),
        (
            if t.playing { "pause" } else { "play" },
            t!("media-play-or-pause"),
            Action::Toggle,
        ),
        ("next", t!("common-next-track"), Action::Next),
    ] {
        let primary = matches!(key, Action::Toggle);
        let d = if primary { 84. } else { 68. } * u;
        let (plate, mark) = themes::key(d, primary).unwrap_or_else(|| {
            (
                el().size(d, d).radius(d / 2.).center().fill(if primary {
                    ink(0.98)
                } else {
                    ink(0.32)
                }),
                if primary { ink(0.15) } else { ink(1.) },
            )
        });
        let inside = plate.child(icons::symbol(icon, 34. * u, mark));
        let button = el().size(d, d).radius(d / 2.).label(label).child(inside);
        let button = if t.title.is_empty() {
            button.opacity(0.42)
        } else if expanded {
            button
                .clickable()
                .on_press(move |s: &mut Deck| press(s, key))
        } else {
            gesture(button, u, move |s| press(s, key))
        };
        keys = keys.child(button)
    }
    keys
}

/// Whether the program that asks the players is not installed.
fn helpless() -> bool {
    #[cfg(target_os = "linux")]
    return !cfg!(any(test, feature = "testing")) && !platform::has("playerctl");
    #[cfg(not(target_os = "linux"))]
    false
}

fn heading(s: &Deck, u: f32, width: f32) -> El {
    let t = &s.music.track;
    let (title, artist) = if t.title.is_empty() {
        if helpless() {
            (
                t!("media-needs-playerctl"),
                t!("media-needs-playerctl-help"),
            )
        } else if s.music.open {
            (t!("media-no-track"), t!("media-no-track-help"))
        } else {
            (t!("widgets-now-playing"), t!("media-tap-to-open"))
        }
    } else {
        (
            t.title.as_str(),
            if t.artist.is_empty() {
                t!("media-active-player")
            } else {
                t.artist.as_str()
            },
        )
    };
    // Long titles rest while nothing plays, so an idle display does not keep working.
    let line = |text, size, color| {
        if t.playing {
            scrolling_label(text, size, width, color)
        } else {
            label(text, size, color).max_w(width).truncate_fade()
        }
    };
    col()
        .center()
        .gap(6. * u)
        .child(line(title, 32. * u, ink(1.)))
        .child(line(artist, 21. * u, ink(0.78)))
}

pub fn tile(s: &Deck, w: f32, h: f32, mode: u8) -> El {
    let t = &s.music.track;
    let played = if t.length > 0. {
        (t.position / t.length) as f32
    } else {
        0.
    };
    let Some((picture, wide, left)) = themes::picture(w, h, played, t.playing) else {
        return bare_tile(s, w, h, mode);
    };
    let gap = h * 0.06;
    let picture = picture.inert().a11y_hidden();
    let rest = bare_tile(s, w - wide - gap, h, mode);
    let line = row().size(w, h).center_y().gap(gap);
    if left {
        line.child(picture).child(rest)
    } else {
        line.child(rest).child(picture)
    }
}

fn bare_tile(s: &Deck, w: f32, h: f32, mode: u8) -> El {
    let u = (w / 380.).min(h / 240.);
    let title = el()
        .size(w, 106. * u)
        .center()
        .radius(18. * u)
        .label(t!("media-open-now-playing"))
        .child(heading(s, u, w * 0.92));
    if s.music.track.title.is_empty() {
        return gesture(
            col()
                .size(w, h)
                .center()
                .gap(12. * u)
                .label(t!("media-open-now-playing"))
                .child(match themes::key(80. * u, true) {
                    Some((plate, mark)) => plate.child(icons::symbol("play", 40. * u, mark)),
                    None => el()
                        .size(80. * u, 80. * u)
                        .radius(40. * u)
                        .center()
                        .gradient(charts::accent(s), tint(s))
                        .child(icons::symbol(
                            "play",
                            40. * u,
                            themes::on_accent(tint(s)).unwrap_or(ink(1.)),
                        )),
                })
                .child(title),
            u,
            move |s| open(s, mode),
        )
        .key("music-open");
    }
    let open = gesture(title, u, move |s| open(s, mode)).key("music-open");
    col()
        .size(w, h)
        .center()
        .gap(10. * u)
        .child(open)
        .child(controls_row(s, u, false))
}

fn open(s: &mut Deck, mode: u8) {
    s.music.open = true;
    s.music.mode = mode;
    s.music.seeking = None;
    request(Action::Read);
}

fn timeline(s: &Deck, w: f32, u: f32) -> El {
    let t = &s.music.track;
    if t.length <= 0. || !t.length.is_finite() {
        return el().h(42. * u);
    }
    let f = s
        .music
        .seeking
        .unwrap_or(t.position / t.length)
        .clamp(0., 1.);
    let x = (w - 20. * u) * f as f32;
    let mut bar = el()
        .size(w, 68. * u)
        .label(t!("media-seek"))
        .child(
            el().absolute(10. * u, 30. * u)
                .size(w - 20. * u, 8. * u)
                .radius(4. * u)
                .fill(ink(0.35)),
        )
        .child(
            el().absolute(10. * u, 30. * u)
                .size(x, 8. * u)
                .radius(4. * u)
                .fill(charts::accent(s)),
        );
    if t.seekable {
        bar = bar
            .child(
                el().absolute(x, 24. * u)
                    .size(20. * u, 20. * u)
                    .radius(10. * u)
                    .fill(ink(1.)),
            )
            .cursor(rune::Cursor::Pointer)
            .on_drag(move |s: &mut Deck, d, tx| {
                if d.cancelled || d.escaped {
                    s.music.seeking = None;
                    return;
                }
                let f = ((d.x - 10. * u) / (d.w - 20. * u)).clamp(0., 1.) as f64;
                if d.phase == rune::Phase::Up {
                    request(Action::Seek(f));
                    s.music.seeking = None;
                    s.music.track.position = f * s.music.track.length;
                } else {
                    s.music.seeking = Some(f)
                }
                tx.instant();
            });
    }
    col().child(bar).child(
        row()
            .w(w)
            .justify_between()
            .child(label(stamp(f * t.length), 19. * u, ink(0.8)))
            .child(label(stamp(t.length), 19. * u, ink(0.8))),
    )
}

pub fn player(s: &Deck, w: f32, h: f32) -> El {
    let u = (w / 1000.).min(h / 590.);
    let c = charts::accent(s);
    let t = &s.music.track;
    let mut links = row().gap(14. * u);
    for (music, name) in [(true, "YouTube Music"), (false, "YouTube")] {
        if s.music.mode != 2 && music != (s.music.mode == 0) {
            continue;
        }
        links = links.child(
            el().size(216. * u, 68. * u)
                .radius(34. * u)
                .center()
                .fill(ink(0.31))
                .clickable()
                .label(t!("media-open", name = name))
                .child(label(name, 22. * u, ink(0.96)))
                .on_press(move |s: &mut Deck| {
                    if music {
                        s.music.open = false;
                        s.ytm.launch()
                    } else {
                        launch_youtube()
                    }
                }),
        );
    }
    let close = el()
        .size(72. * u, 72. * u)
        .radius(36. * u)
        .center()
        .fill(ink(0.31))
        .clickable()
        .label(t!("media-back-to-widgets"))
        .child(icons::symbol("close", 32. * u, ink(0.98)))
        .on_press(|s: &mut Deck| s.music.open = false)
        .key("music-close");
    el().size(w, h)
        .center()
        .gradient(ink(0.225), ink(0.11))
        .child(
            col()
                .center()
                .gap(22. * u)
                .child(label(t!("media-now-playing-title"), 18. * u, c))
                .child(heading(s, 1.35 * u, 800. * u))
                .child(if t.title.is_empty() {
                    el().size(108. * u, 108. * u)
                        .radius(54. * u)
                        .center()
                        .gradient(c, tint(s))
                        .child(icons::symbol("play", 54. * u, ink(1.)))
                } else {
                    col()
                        .center()
                        .gap(22. * u)
                        .child(timeline(s, 730. * u, u))
                        .child(controls_row(s, 1.45 * u, true))
                })
                .child(links)
                .child(label(t!("media-opens-in-browser"), 18. * u, ink(0.72))),
        )
        .child(close.absolute(w - 104. * u, 26. * u))
        .key("music-player")
        .transition(rune::Transition::opacity())
}

pub fn long_scene(s: &mut Deck) {
    scene(s);
    layout::compact_player(s);
    s.music.track = Track {
        title: "Where the Northern Lights Meet the Midnight Sea".into(),
        artist: "Evening Sessions".into(),
        playing: true,
        ..Default::default()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_only_for_a_widget_in_view() {
        let mut s = init();
        let mut item = s.layouts[0][0];
        item.kind = kinds::NOW_PLAYING;
        s.layouts = vec![vec![], vec![item]];
        s.page = 0;
        assert!(!asks(&s, true));
        s.page = 1;
        assert!(asks(&s, true));
        assert!(!asks(&s, false));
    }

    #[test]
    fn play_and_pause_change_at_once() {
        let mut s = init();
        let song = |playing| Track {
            title: "A song".into(),
            playing,
            ..Default::default()
        };
        s.music.track = song(true);
        press(&mut s, Action::Toggle);
        assert!(!s.music.track.playing);
        // The player needs a moment, and then its word counts.
        let now = Instant::now();
        assert!(!settled(song(true), Some((now, false))).playing);
        let before = now.checked_sub(DELAY).unwrap();
        assert!(settled(song(true), Some((before, false))).playing);
        assert!(settled(song(true), None).playing);
    }

    #[test]
    fn the_time_goes_on_between_two_reports() {
        assert_eq!(along(10., 200., 5.), 15.);
        assert_eq!(along(190., 200., 30.), 200.);
        // A clock that was set back, a player without a time, and a radio station.
        assert_eq!(along(10., 200., -5.), 10.);
        assert_eq!(along(10., 200., 1e10), 10.);
        assert_eq!(along(10., 0., 5.), 10.);
    }

    #[test]
    fn the_player_that_is_on_is_shown() {
        let track = |playing| {
            Some(Track {
                playing,
                ..Default::default()
            })
        };
        let pick = |last, all: [Option<Track>; 2]| shown(last, |i| all[i].clone()).map(|p| p.0);
        assert_eq!(pick(0, [track(false), track(true)]), Some(1));
        assert_eq!(pick(1, [track(false), track(false)]), Some(1));
        assert_eq!(pick(1, [track(false), None]), Some(0));
        assert_eq!(pick(0, [None, None]), None);
    }

    #[test]
    fn one_line_of_playerctl_tells_everything() {
        let t = told("Playing\t1500000\t200000000\tA song\tSomebody").unwrap();
        assert_eq!(
            (t.title.as_str(), t.artist.as_str()),
            ("A song", "Somebody")
        );
        assert_eq!((t.playing, t.position, t.length), (true, 1.5, 200.));
        // A radio station has no length and nobody who sings.
        let t = told("Paused\t\t\tStation").unwrap();
        assert!(!t.playing && !t.seekable && t.artist.is_empty());
        assert!(told("No players found").is_none());
    }
}
