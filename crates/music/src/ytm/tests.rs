use super::*;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;

#[test]
fn stream_duration_corrects_seek_and_retries_lyrics() {
    let mut m = State::default();
    m.expanded = true;
    m.receive(json!({"resume":[{"id":"a","title":"Song","artist":"Artist"}],"index":0,"ms":42000}));
    m.ask_lyrics();
    let first = m.lyric_token;
    assert_eq!(m.fraction(), 0.);
    m.receive(json!({"g":0,"ms":42000,"duration":210}));
    assert_eq!(m.fraction(), 0.2);
    assert!(m.lyric_token > first);
    m.receive(json!({"g":0,"lyrics":"ignored","token":first}));
    assert!(m.lyrics.is_none());
    m.receive(json!({"g":0,"lyrics":"","token":m.lyric_token,"timed":[[41000,"current"]]}));
    assert_eq!(m.timed.len(), 1);
    m.receive(json!({"g":0,"ms":42000,"duration":0}));
    m.receive(json!({"g":9,"ms":82000,"duration":300}));
    assert_eq!(m.now().unwrap().len, 210);
    assert_eq!(m.fraction(), 0.2);
}

/// Runs the real worker with the real player state.
/// Set MARGO_PLAYER to the built margo-player. Plays muted.
#[test]
#[ignore = "needs a network connection, an audio device and MARGO_PLAYER"]
fn player_live() {
    let folder = std::env::temp_dir().join(format!("deck-live-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut child = Command::new(std::env::var_os("MARGO_PLAYER").unwrap())
        .arg("--online")
        .current_dir(&folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let (tx, rx) = mpsc::channel();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send(serde_json::from_str::<Value>(&line).unwrap());
        }
    });
    let mut m = State::default();
    let mut say = |v: Value| writeln!(input, "{v}").unwrap();
    let wait = |m: &mut State, what: &str, done: &dyn Fn(&State) -> bool| {
        let end = Instant::now() + std::time::Duration::from_secs(15);
        while !done(m) {
            assert!(Instant::now() < end, "{what}: {}", m.notice);
            if let Ok(v) = rx.recv_timeout(std::time::Duration::from_millis(100)) {
                m.receive(v);
            }
        }
    };
    say(json!({"op":"volume","value":0}));
    for (op, q) in [
        ("home", ""),
        ("charts", ""),
        ("album", "MPREb_K8qWMWVqXGi"),
        ("artist", "UCRr1xG_2WIDs18a6cIiCxeA"),
        ("search", "daft punk instant crush"),
    ] {
        m.browse(op, q, op);
        say(json!({"op":op,"q":q,"request":m.request}));
        wait(&mut m, op, &|m| !m.busy);
        assert!(!m.rows.is_empty(), "{op} is empty: {}", m.notice);
    }
    m.choose(0);
    let t = m.now().unwrap().clone();
    say(json!({"op":"play","id":t.id,"art":t.art,"len":t.len,"g":m.g,"at":0}));
    wait(&mut m, "play", &|m| {
        m.playback == Playback::Playing && m.ms > 500 && m.cover.is_some()
    });
    assert!(m.playback_error.is_empty());
    let end = m.now().unwrap().len * 1000;
    m.prefs.advance = false;
    say(json!({"op":"seek","at":end - 1500}));
    wait(&mut m, "end", &|m| m.playback == Playback::Idle);
    drop(input);
    child.wait().unwrap();
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn invalid_resume_does_not_create_a_player() {
    let mut m = State::default();
    m.receive(json!({"resume":[{"id":"x"}],"index":50}));
    assert!(m.now().is_none());
    m.receive(json!({"resume":[{"id":"x","len":20}],"index":0,"ms":20000}));
    assert_eq!(m.ms, 0);
}

#[test]
fn more_likes_append_and_ignore_old_responses() {
    let mut m = State::default();
    m.account = true;
    m.open_likes();
    m.receive(json!({"page_for":1,"next":"abc"}));
    m.receive(json!({"request":1,"rows":[{"id":"a"}]}));
    m.more_likes();
    m.receive(json!({"page_for":2,"next":null}));
    m.receive(json!({"request":2,"rows":[{"id":"b"}]}));
    assert_eq!(m.rows.len(), 2);
    assert!(m.more.is_none());
    m.show_home("");
    m.receive(json!({"request":2,"rows":[{"id":"old"}]}));
    assert!(m.rows.is_empty());
}

#[test]
fn songs_that_cannot_play_are_skipped_a_few_times() {
    let song = |n: usize| Item {
        id: format!("song-{n}"),
        title: format!("Song {n}"),
        rank: n,
        ..Default::default()
    };
    let mut m = State {
        queue: (0..9).map(song).collect(),
        ..Default::default()
    };
    m.prefs.advance = true;
    let fail = |m: &mut State, broken: bool| {
        m.receive(json!({"g":m.g,"state":"failed","reason":"Unavailable","broken":broken}))
    };
    m.play(0);
    fail(&mut m, true);
    assert_eq!((m.index, m.playback == Playback::Loading), (1, true));
    // A lost connection would fail for every song, so the queue stays where it is.
    fail(&mut m, false);
    assert_eq!((m.index, m.playback == Playback::Failed), (1, true));
    for _ in 0..9 {
        fail(&mut m, true)
    }
    assert_eq!((m.index, m.playback == Playback::Failed), (4, true));
    // A song that plays starts the count again.
    m.receive(json!({"g":m.g,"state":"playing"}));
    fail(&mut m, true);
    assert_eq!(m.index, 5);
    m.prefs.advance = false;
    fail(&mut m, true);
    assert_eq!(m.index, 5);
    // The only song is not tried again and again.
    m.prefs.advance = true;
    m.broken = 0;
    m.queue.truncate(1);
    m.repeat = Repeat::All;
    m.play(0);
    let g = m.g;
    fail(&mut m, true);
    assert_eq!((m.g, m.playback == Playback::Failed), (g, true));
}

#[test]
fn a_failed_song_keeps_its_reason() {
    let mut m = State::default();
    m.receive(json!({"g":m.g,"state":"failed","reason":"Track unavailable"}));
    assert!(m.playback == Playback::Failed);
    m.notice.clear();
    assert_eq!(m.playback_error, "Track unavailable");
}

#[test]
fn a_failed_song_is_logged_without_its_name() {
    let mut m = State::default();
    // The player says it again for each try.
    for reason in [t!("player-no-speakers"), t!("player-no-speakers")] {
        m.receive(json!({"g":m.g,"state":"failed","reason":reason}))
    }
    m.playback_error.clear();
    m.receive(json!({"g":m.g,"state":"failed","reason":"Blue Monday is gone"}));
    let lines = margo_log::lines();
    let known = "A song does not play: No speakers or headphones found.";
    let times = lines.iter().filter(|l| l.text == known).map(|l| l.times);
    assert_eq!(times.sum::<u32>(), 1);
    assert!(lines.iter().any(|l| l.text == "A song does not play"));
    assert!(lines.iter().all(|l| !l.text.contains("Monday")));
}

#[test]
fn appearance_and_content_round_trip() {
    let mut p: Preferences = serde_json::from_str("{}").unwrap();
    assert!(p.appearance.centered && !p.content.clean);
    p.appearance.bars = true;
    p.content.clean = true;
    let p: Preferences = serde_json::from_value(json!(p)).unwrap();
    assert!(p.appearance.bars && p.content.clean);
}

#[test]
fn sidebar_reverses_and_spectrum_ignores_old_songs() {
    let mut m = State::default();
    m.toggle_sidebar(false);
    m.sidebar_motion = Some((
        Instant::now()
            .checked_sub(std::time::Duration::from_millis(120))
            .unwrap(),
        1.,
    ));
    let f = m.sidebar_fraction(false);
    assert!(f > 0.2 && f < 0.8);
    m.toggle_sidebar(false);
    assert!((m.sidebar_fraction(false) - f).abs() < 0.1);
    m.prefs.appearance.motion = 0;
    m.toggle_sidebar(false);
    assert_eq!(m.sidebar_fraction(false), 0.);
    // What someone chose counts more than the shape of the screen.
    assert!(!m.names(true) && State::default().names(false) && !State::default().names(true));
    m.spectrum_on = true;
    m.g = 3;
    m.receive(json!({"spectrum":[1.0],"g":2}));
    assert_eq!(m.bands[0], 0.);
    m.receive(json!({"spectrum":[1.0],"g":3}));
    assert!(m.bands[0] > 0.);
}

#[test]
fn mute_restores_the_selected_level() {
    let mut m = State::default();
    m.set_level(0.37);
    m.set_level(0.);
    assert_eq!(m.level(), 0.);
    m.set_level(m.volume.unwrap());
    assert_eq!(m.level(), 0.37);
    m.set_level(2.);
    assert_eq!(m.level(), 1.);
}

#[test]
fn latest_search_and_song_win() {
    let mut m = State::default();
    m.launch();
    m.browse("search", "first", "Songs");
    m.browse("search", "second", "Songs");
    m.receive(json!({"request":2,"rows":[{"id":"a"},{"id":"b"}]}));
    m.receive(json!({"request":1,"rows":[]}));
    m.choose(0);
    let token = m.similar.as_ref().unwrap().0;
    m.receive(json!({"radio":true,"token":token,"rows":[{"id":"b"}]}));
    m.play(1);
    m.receive(json!({"g":1,"state":"end"}));
    m.receive(json!({"g":2,"state":"playing"}));
    m.dismiss();
    m.toggle();
    assert!(!m.open && m.playback == Playback::Paused);
    m.launch();
    assert_eq!(m.now().unwrap().id, "b");
    assert_eq!(m.g, 2);
}

#[test]
fn playlist_opens_without_replacing_queue() {
    let mut m = State::default();
    m.receive(json!({"request":0,"rows":[{"id":"a"},{"id":"b"}]}));
    m.choose(0);
    m.receive(json!({"request":0,"rows":[{"id":"pl","title":"Saved","list":true}]}));
    m.choose(0);
    assert_eq!(m.heading, "Saved");
    assert_eq!(m.now().unwrap().id, "a");
    m.receive(json!({"g":1,"state":"end"}));
    assert_eq!(m.now().unwrap().id, "b");
}

#[test]
fn results_come_while_typing_and_stay_one_page() {
    let mut m = State::default();
    m.show_home("");
    m.open_search();
    assert!(m.keys && m.searching() && !m.busy && m.back.len() == 1);
    m.query = rune::TextEdit::new("daf");
    m.follow_search("daf");
    m.receive(json!({"request":m.request,"rows":[{"id":"a"}]}));
    m.query = rune::TextEdit::new("daft");
    m.follow_search("daft");
    // The old results stay until the new ones are there.
    assert!(m.rows.len() == 1 && m.keys && m.back.len() == 1);
    let request = m.request;
    m.search();
    assert!(m.request == request && !m.keys && m.recent() == ["daft"]);
    // Leaving the page empties the field, and coming back fills it.
    m.navigate(false);
    assert!(m.query.text.is_empty() && m.way == -1. && !m.typing());
    m.navigate(true);
    assert!(m.query.text == "daft" && m.way == 1. && !m.typing());
}

#[test]
fn an_album_brings_its_front() {
    let mut m = State::default();
    m.browse("album", "x", "LP");
    let front = json!({"title":"LP","by":"Band","year":"2001","art":"u"});
    m.receive(json!({"page_for":m.request - 1,"front":front}));
    assert!(m.front.is_none());
    m.receive(json!({"page_for":m.request,"front":front}));
    assert_eq!(m.front.as_ref().unwrap().by, "Band");
    m.show_home("");
    assert!(m.front.is_none() && m.way == 1.);
}

#[test]
fn a_lost_network_can_be_waited_for_or_paused() {
    let mut m = State::default();
    m.receive(json!({"resume":[{"id":"x","len":20}],"index":0,"ms":5000}));
    m.toggle();
    let lost =
        |m: &mut State| m.receive(json!({"g":m.g,"state":"failed","reason":"Lost","again":true}));
    lost(&mut m);
    assert!(m.playback == Playback::Loading && !m.loads() && m.runs());
    assert_eq!(m.playback_error, "Lost");
    m.receive(json!({"g":m.g,"state":"playing"}));
    assert!(m.playback == Playback::Playing);
    assert!(m.playback_error.is_empty() && m.notice.is_empty());
    lost(&mut m);
    m.toggle();
    // What the player said before it heard of the pause changes nothing.
    lost(&mut m);
    m.receive(json!({"g":m.g,"state":"playing"}));
    assert!(m.playback == Playback::Paused && m.playback_error.is_empty());
}

#[test]
fn lyrics_without_an_answer_are_not_none() {
    let mut m = State {
        verse: true,
        ..Default::default()
    };
    m.receive(json!({"resume":[{"id":"x","len":20}],"index":0}));
    m.ask_lyrics();
    assert!(m.asking);
    m.receive(json!({"g":m.g,"token":m.lyric_token,"unanswered":"lyrics"}));
    assert!(!m.asking && m.lyrics.is_none() && m.unsung.about("x"));
    m.ask_lyrics();
    assert!(!m.asking, "not at once");
    // A player that ends takes the question with it.
    m.unsung = Default::default();
    m.ask_lyrics();
    m.disconnected();
    assert!(!m.asking);
}
