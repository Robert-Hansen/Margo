use super::*;
use rune::Cx;

/// The music page over a whole display.
pub fn draw(s: &Deck, cx: &mut Cx<Deck>) -> El {
    themes::motion::enter(themes::motion::Place::Display, s.chart_settings.still);
    let (w, h) = cx.window_size();
    shell(s, w, h)
}

#[test]
fn restore_keeps_the_queue_and_waits_for_play() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.ytm;
    m.browse("playlist", "id", "Late night");
    m.receive(json!({"request":m.request,"rows":[{"id":"a","len":300},{"id":"b","len":260},{"id":"c","len":320}]}));
    m.choose(1);
    m.toggle_shuffle();
    m.cycle_repeat();
    m.seek(43025);
    m.set_level(0.35);
    m.set_level(0.);
    let mut event = m.snapshot();
    event["resume"] = event["queue"].take();
    let mut fresh = State::default();
    fresh.receive(event.clone());
    assert!(
        fresh.playback == Playback::Ready
            && fresh.shuffle
            && fresh.repeat == Repeat::All
            && fresh.muted
    );
    assert_eq!(fresh.source, "Late night");
    assert_eq!(fresh.now().unwrap().id, "b");
    assert_eq!(fresh.ms, 43025);
    assert_eq!(fresh.volume, Some(0.35));
    assert_eq!(fresh.queue.len(), 3);
    fresh.toggle_shuffle();
    assert_eq!(fresh.index, 1);
    fresh.seek(51300);
    fresh.toggle();
    assert_eq!(fresh.ms, 51300);
    assert!(fresh.playback == Playback::Loading);
    fresh.receive(event);
    assert_eq!(fresh.ms, 51300);
    fresh.next_song();
    assert_eq!(fresh.ms, 0);
    assert_eq!(fresh.now().unwrap().id, "c");
}

#[test]
fn shuffle_restores_order_and_repeat_handles_boundaries() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.ytm;
    m.play(3);
    let g = m.g;
    m.toggle_shuffle();
    assert_eq!(m.now().unwrap().id, "3");
    assert_eq!(m.g, g);
    let mut ids = m.queue.iter().map(|t| t.rank).collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, (0..6).collect::<Vec<_>>());
    m.next_song();
    m.previous();
    assert_eq!(m.now().unwrap().id, "3");
    m.toggle_shuffle();
    assert_eq!(m.index, 3);
    assert!(m.queue.iter().enumerate().all(|(i, t)| i == t.rank));
    m.play(5);
    m.cycle_repeat();
    m.receive(json!({"g":m.g,"state":"end"}));
    assert_eq!(m.index, 0);
    m.cycle_repeat();
    let g = m.g;
    m.receive(json!({"g":g,"state":"end"}));
    assert_eq!(m.index, 0);
    assert_eq!(m.g, g + 1);
    m.next_song();
    assert_eq!(m.index, 1);
    m.cycle_repeat();
    m.play(5);
    m.receive(json!({"g":m.g,"state":"end"}));
    assert!(m.playback == Playback::Idle);
}

#[test]
fn explicit_filter_and_confirmed_skip() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.ytm;
    m.account = true;
    m.prefs.content.clean = true;
    m.prefs.content.skip = true;
    m.queue[1].explicit = true;
    m.rows = m.queue.clone();
    assert!(!m.matches().contains(&1));
    m.play(0);
    m.rate(true, true);
    assert_eq!(m.index, 0);
    m.receive(json!({"version":m.serial,"rating":"0","liked":null,"disliked":true}));
    assert_eq!(m.index, 0);
    m.rate(true, true);
    m.receive(json!({"version":m.serial,"rating":"0","liked":false,"disliked":true}));
    assert_eq!(m.index, 2);
    m.previous();
    assert_eq!(m.index, 0);
    m.queue.iter_mut().for_each(|t| t.explicit = true);
    m.repeat = Repeat::All;
    m.next_song();
    assert_eq!(m.index, 0);
}

#[test]
fn ratings_follow_the_track_and_only_commit_on_success() {
    let mut s = init();
    scene(&mut s);
    let m = &mut s.ytm;
    m.account = true;
    m.play(0);
    let lookup = m.serial;
    m.request_rating(true);
    let write = m.serial;
    m.receive(json!({"version":lookup,"rating":"0","liked":false}));
    assert!(m.ratings["0"].pending);
    m.play(1);
    m.receive(json!({"version":write,"rating":"0","liked":true}));
    assert!(m.ratings["0"].liked && !m.ratings["1"].liked);
    m.open_likes();
    m.receive(json!({"request":m.request,"rows":[{"id":"a","rating_id":"v"}]}));
    m.choose(0);
    assert!(m.ratings["v"].liked);
    m.request_rating(true);
    m.receive(json!({"version":m.serial,"rating":"v","liked":null}));
    assert!(m.ratings["v"].liked && m.ratings["v"].failed);
    m.request_rating(true);
    m.receive(json!({"version":m.serial,"rating":"v","liked":false}));
    assert!(m.rows.is_empty());
    assert_eq!(m.now().unwrap().id, "a");
    m.receive(json!({"account":false}));
    assert!(m.ratings.is_empty());
}

#[test]
fn sync_follows_seek_and_pause() {
    let mut m = State::default();
    m.receive(json!({"g":0,"lyrics":"","timed":[[5000,"b"],[1000,"a"]]}));
    assert_eq!(phase_at(&m.timed, 0), (0, 0.));
    assert_eq!(phase_at(&m.timed, 2000), (1, 1.));
    assert_eq!(phase_at(&m.timed, 5195), (2, 0.5));
    m.seek(7100);
    assert_eq!(phase_at(&m.timed, m.time_ms()), (2, 1.));
    m.seek(1650);
    assert_eq!(phase_at(&m.timed, m.time_ms()), (1, 1.));
    m.receive(json!({"g":9,"ms":0}));
    assert_eq!(m.time_ms(), 1650);
}
