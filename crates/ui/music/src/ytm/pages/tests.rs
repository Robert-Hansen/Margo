//! The pages under a finger, on the wide screen and on others.
use super::*;
use rune::{Env, Runtime};
use search::{found_scene, suggest_scene};
use touch::Picker;
use ytm::tests::draw;

type Screen = Runtime<Deck>;

const LOW: (f32, f32) = (2560., 720.);

fn run(scene: fn(&mut Deck), size: (f32, f32)) -> Screen {
    let mut s = init();
    scene(&mut s);
    let mut rt = Runtime::new(s, draw, size, Env::new(true, 1.));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Screen) {
    for _ in 0..60 {
        rt.frame(0.016);
    }
}

fn ids(rt: &Screen) -> Vec<String> {
    ytm::queued(&rt.state)
}

/// Pulls the handle of a song and lets go.
fn pull(rt: &mut Screen, place: usize, by: f32) {
    let (x, y) = rt.find(&format!("ytm-grip-{place}")).unwrap();
    rt.pointer_down(x, y);
    for i in 1..=8 {
        rt.pointer_move(x, y + by * i as f32 / 8.);
        rt.frame(0.016);
    }
    assert!(rt.state.ytm.lifted.is_some());
    rt.pointer_up(x, y + by);
    settle(rt)
}

#[test]
fn a_song_is_pulled_to_another_place() {
    let mut rt = run(expanded_scene, LOW);
    assert_eq!(ids(&rt), ["0", "1", "2", "3", "4", "5"]);
    let step = rt.find("ytm-grip-2").unwrap().1 - rt.find("ytm-grip-1").unwrap().1;
    pull(&mut rt, 1, 2. * step);
    assert_eq!(ids(&rt), ["0", "2", "3", "1", "4", "5"]);
    assert!(rt.state.ytm.lifted.is_none() && ytm::playing(&rt.state) == 0);
    // The current song stays at the top.
    pull(&mut rt, 2, -5. * step);
    assert_eq!(ids(&rt), ["0", "3", "2", "1", "4", "5"]);
}

#[test]
fn the_queue_is_cleared_by_holding() {
    let mut rt = run(expanded_scene, LOW);
    testing::tap(&mut rt, "ytm-queue-clear");
    assert_eq!(ids(&rt).len(), 6);
    testing::hold(&mut rt, "ytm-queue-clear");
    assert_eq!(ids(&rt), ["0"]);
    settle(&mut rt);
    assert!(rt.find("ytm-queue-clear").is_none());
}

#[test]
fn a_wide_screen_shows_lyrics_and_queue_at_once() {
    let rt = run(timed_scene, LOW);
    assert!(rt.state.ytm.sings() && rt.state.ytm.lists());
    assert!(rt.find("ytm-up-next").is_some());
    let rt = run(timed_scene, (1280., 800.));
    assert!(rt.state.ytm.sings() && !rt.state.ytm.lists());
    assert!(rt.find("ytm-up-next").is_none());
}

#[test]
fn an_album_plays_from_its_page() {
    for size in [LOW, (1280., 800.)] {
        let mut rt = run(album_scene, size);
        testing::tap(&mut rt, "ytm-page-mix");
        assert!(rt.state.ytm.shuffle);
        testing::tap(&mut rt, "ytm-page-play");
        let m = &rt.state.ytm;
        assert!(!m.shuffle && m.index == 0 && m.queue.len() == 12);
        assert_eq!(m.source, "Evening piano");
        testing::tap(&mut rt, "ytm-card-3");
        assert_eq!(ytm::playing(&rt.state), 3);
    }
}

#[test]
fn the_menu_stands_beside_a_player_that_works() {
    let mut rt = run(album_scene, LOW);
    let g = rt.state.ytm.g;
    testing::tap(&mut rt, "ytm-more-2");
    assert_eq!(rt.state.ytm.picker, Some(Picker::Song));
    assert_eq!(rt.state.ytm.g, g);
    settle(&mut rt);
    testing::tap(&mut rt, "ytm-shuffle");
    assert!(rt.state.ytm.shuffle && rt.state.ytm.picker.is_some());
    testing::tap(&mut rt, "ytm-menu-cancel");
    assert!(rt.state.ytm.picker.is_none());
    testing::tap(&mut rt, "ytm-more-2");
    settle(&mut rt);
    // Beside the menu.
    let (x, y) = rt.find("ytm-page-play").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    assert!(rt.state.ytm.picker.is_none() && rt.state.ytm.g == g);
}

#[test]
fn results_stand_beside_the_keys() {
    let mut rt = run(results_scene, LOW);
    assert!(rt.state.ytm.keys);
    let keys = rt.find("ytm-keys").unwrap().0;
    assert!(rt.find("ytm-best").unwrap().0 > keys);
    testing::tap(&mut rt, "ytm-kind-Songs");
    let m = &mut rt.state.ytm;
    assert!(m.keys && m.search_kind() == "Songs" && m.busy);
    m.receive(json!({"request":m.request,"rows":[{"id":"x","title":"X"}]}));
    rt.invalidate();
    settle(&mut rt);
    testing::tap(&mut rt, "ytm-card-0");
    assert_eq!(ids(&rt), ["x"]);
    // A smaller screen has room for one of them.
    let mut rt = run(results_scene, (1280., 800.));
    assert!(rt.find("ytm-best").is_none());
    testing::tap(&mut rt, "ytm-keyboard");
    settle(&mut rt);
    testing::tap(&mut rt, "ytm-best");
    assert_eq!(ids(&rt), ["s0"]);
}

#[test]
fn shelves_and_moods_move_sideways() {
    let mut rt = run(home_scene, LOW);
    let before = rt.find("ytm-shelf-0").unwrap().0;
    let (x, y) = rt.find("ytm-card-9").unwrap();
    rt.pointer_down(x, y);
    for i in 1..=8 {
        rt.pointer_move(x - 60. * i as f32, y);
        rt.frame(0.016);
    }
    rt.pointer_up(x - 480., y);
    settle(&mut rt);
    assert!(rt.find("ytm-shelf-0").unwrap().0 < before);
    // The last mood does not fit, and is still within reach.
    testing::reach(&mut rt, "ytm-mood-8");
    assert_eq!(rt.state.ytm.mood, "sleep");
}

#[test]
fn a_wide_screen_starts_with_signs_only() {
    let mut rt = run(home_scene, LOW);
    let narrow = rt.find("ytm-back").unwrap().0;
    testing::tap(&mut rt, "ytm-sidebar");
    assert_eq!(rt.state.ytm.named, Some(true));
    std::thread::sleep(std::time::Duration::from_millis(700));
    rt.invalidate();
    settle(&mut rt);
    assert!(rt.find("ytm-back").unwrap().0 > narrow + 50.);
    testing::tap(&mut rt, "ytm-find");
    assert!(rt.state.ytm.keys && rt.state.ytm.searching());
}

fn covers(rt: &Screen, key: &str) -> Vec<[f32; 4]> {
    let all = rt.elements().into_iter();
    let all = all.filter(|e| e.path.ends_with(key) || e.key.as_deref() == Some(key));
    all.map(|e| e.rect).collect()
}

fn near(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 2.5)
}

#[test]
fn the_cover_flies_from_the_bar_to_its_place() {
    for size in [LOW, (1280., 800.)] {
        let mut rt = run(scene, size);
        let pose = |rt: &mut Screen, pulled: Option<f32>, open: bool| {
            rt.state.ytm.pulled = pulled;
            rt.state.ytm.expanded = open;
            rt.invalidate();
            settle(rt);
        };
        let small = covers(&rt, "cover-0")[0];
        pose(&mut rt, Some(0.001), false);
        let start = covers(&rt, "ytm-flight")[0];
        assert!(near(start, small), "{size:?}: {start:?} {small:?}");
        pose(&mut rt, Some(0.999), false);
        let end = covers(&rt, "ytm-flight")[0];
        pose(&mut rt, None, true);
        assert!(covers(&rt, "ytm-flight").is_empty());
        let large = covers(&rt, "cover-0").into_iter();
        let large = large.max_by(|a, b| a[2].total_cmp(&b[2])).unwrap();
        assert!(near(end, large), "{size:?}: {end:?} {large:?}");
    }
}

#[test]
fn nothing_flies_while_motion_is_off() {
    let mut rt = run(scene, LOW);
    testing::tap(&mut rt, "ytm-expand");
    rt.frame(0.016);
    assert_eq!(covers(&rt, "ytm-flight").len(), 1);
    let mut s = init();
    scene(&mut s);
    s.chart_settings.still = true;
    let mut rt = Runtime::new(s, draw, LOW, Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-expand");
    assert!(covers(&rt, "ytm-flight").is_empty());
    assert!(rt.find("ytm-up-next").is_some());
}

#[test]
fn songs_glide_when_the_queue_changes() {
    let mut rt = run(expanded_scene, LOW);
    let key = "queue-2-1";
    let before = rt.find(key).unwrap().1;
    rt.update(|s: &mut Deck, tx| {
        s.ytm.next_song();
        tx.instant()
    });
    rt.frame(0.016);
    rt.frame(0.05);
    let moving = rt.find(key).unwrap().1;
    settle(&mut rt);
    let after = rt.find(key).unwrap().1;
    assert!(
        before > moving && moving > after,
        "{before} {moving} {after}"
    );
}

#[test]
fn a_suggestion_searches() {
    let mut rt = run(suggest_scene, LOW);
    testing::tap(&mut rt, "ytm-word-1");
    let m = &rt.state.ytm;
    assert_eq!(m.query.text, "daft punk get lucky");
    assert!(m.searching() && !m.keys && !m.suggests());
    assert_eq!(m.recent(), ["daft punk get lucky"]);
}

#[test]
fn kinds_change_the_results() {
    let mut rt = run(found_scene, LOW);
    assert_eq!(rt.state.ytm.search_kind(), "Albums");
    let before = rt.state.ytm.back.len();
    testing::tap(&mut rt, "ytm-kind-Artists");
    let m = &rt.state.ytm;
    assert!(m.search_kind() == "Artists" && m.busy && m.query.text == "daft punk");
    // Going back leaves the search instead of walking through the kinds.
    assert_eq!(m.back.len(), before);
}

#[test]
fn long_names_stay_inside_their_buttons() {
    for size in [LOW, (1280., 800.), (720., 1280.)] {
        let rt = run(queue_menu_scene, size);
        let u = (size.0 / 1480.).min(size.1 / 680.);
        let all = rt.elements();
        let mut long = 0;
        for name in ["Remove from queue", "Remove dislike", "Start radio"] {
            let tile = all
                .iter()
                .find(|e| e.role == "button" && e.label.as_deref() == Some(name));
            let text = all
                .iter()
                .find(|e| e.text.as_deref() == Some(name))
                .unwrap();
            let [x, y, w, h] = tile.unwrap().rect;
            let [a, b, c, d] = text.rect;
            assert!(a >= x && b >= y && a + c <= x + w && b + d <= y + h);
            // The place of a text says nothing about letters that run out of it.
            let font = studio::font(18. * u, 600.);
            let (wide, line) = rune_text::measure(name, &[], font, None);
            if wide > c + 1. {
                assert!(d > line * 1.5, "{size:?}: {name} is cut off");
                long += 1
            }
        }
        assert!(long > 0);
    }
}

#[test]
fn the_first_touch_only_ends_the_large_view() {
    for size in [LOW, (1280., 800.), (720., 1280.)] {
        let mut rt = run(calm_scene, size);
        assert!(rt.find("ytm-calm").is_some() && rt.find("ytm-play").is_none());
        let g = rt.state.ytm.g;
        // Where the player has its button for the next song.
        let (x, y) = (size.0 * 0.54, size.1 * 0.92);
        rt.pointer_down(x, y);
        rt.frame(0.016);
        // It ends at once, not when the finger is lifted.
        assert!(!rt.state.ytm.calm.on);
        rt.pointer_up(x, y);
        std::thread::sleep(std::time::Duration::from_millis(380));
        rt.invalidate();
        settle(&mut rt);
        let m = &rt.state.ytm;
        assert!(m.g == g && m.playback == Playback::Playing && m.expanded);
        assert!(rt.find("ytm-calm").is_none());
        testing::tap(&mut rt, "ytm-play");
        assert!(rt.state.ytm.playback == Playback::Paused);
    }
}

#[test]
fn any_touch_keeps_the_buttons() {
    let mut rt = run(timed_scene, LOW);
    let old = Instant::now().checked_sub(calm::WAIT).unwrap();
    rt.state.ytm.calm.since = Some(old);
    testing::tap(&mut rt, "ytm-shuffle");
    rt.state.ytm.settle_down();
    assert!(!rt.state.ytm.calm.on && rt.state.ytm.shuffle);
}

#[test]
fn a_song_that_was_swiped_away_comes_back() {
    for size in [LOW, (1280., 800.)] {
        let mut rt = run(undo_scene, size);
        assert_eq!(ids(&rt), ["0", "1", "3", "4", "5"]);
        testing::tap(&mut rt, "ytm-undo");
        assert_eq!(ids(&rt), ["0", "1", "2", "3", "4", "5"]);
        settle(&mut rt);
        assert!(rt.find("ytm-undo").is_none());
    }
}

#[test]
fn similar_songs_are_queued_once_or_played() {
    let mut rt = run(alike_scene, LOW);
    assert_eq!(ids(&rt).last().unwrap(), "song-21");
    testing::tap(&mut rt, "ytm-alike-add-0");
    settle(&mut rt);
    testing::tap(&mut rt, "ytm-alike-add-0");
    assert_eq!(ids(&rt)[6..], ["song-21", "song-20"]);
    testing::tap(&mut rt, "ytm-alike-2");
    assert_eq!(rt.state.ytm.now().unwrap().id, "song-22");
}

#[test]
fn words_stand_between_the_field_and_the_keys() {
    let mut rt = run(suggest_scene, LOW);
    let y = |rt: &Screen, key: &str| rt.find(key).unwrap().1;
    assert!(y(&rt, "ytm-query") < y(&rt, "ytm-word-0"));
    assert!(y(&rt, "ytm-word-0") < y(&rt, "ytm-key-digits"));
    testing::tap(&mut rt, "ytm-key-digits");
    assert!(rt.state.ytm.digits);
    let seven = rt.elements().into_iter();
    let mut seven = seven.filter(|e| e.role == "button" && e.label.as_deref() == Some("7"));
    let [x, y, w, h] = seven.next().unwrap().rect;
    rt.pointer_down(x + w / 2., y + h / 2.);
    rt.pointer_up(x + w / 2., y + h / 2.);
    rt.frame(0.016);
    assert_eq!(rt.state.ytm.query.text, "daft pu7");
    testing::tap(&mut rt, "ytm-clear");
    assert!(rt.state.ytm.query.text.is_empty() && rt.state.ytm.keys);
    testing::tap(&mut rt, "ytm-keyboard");
    assert!(!rt.state.ytm.keys);
}

#[test]
fn an_artist_is_shuffled_or_starts_a_radio() {
    let mut rt = run(artist_scene, LOW);
    testing::tap(&mut rt, "ytm-page-radio");
    let (_, seed) = rt.state.ytm.radio.as_ref().unwrap();
    assert_eq!(seed.id, "song-10");
    testing::tap(&mut rt, "ytm-page-mix");
    assert!(rt.state.ytm.shuffle && ids(&rt).len() == 5);
}

#[test]
fn the_sleep_timer_leaves_the_player_free() {
    let mut rt = run(sleep_scene, LOW);
    testing::tap(&mut rt, "ytm-shuffle");
    assert!(rt.state.ytm.shuffle && rt.state.ytm.picker == Some(Picker::Sleep));
    testing::tap(&mut rt, "ytm-pick-4");
    let m = &rt.state.ytm;
    assert!(m.picker.is_none() && m.sleep_choice == 4);
    testing::tap(&mut rt, "ytm-sleep");
    testing::tap(&mut rt, "ytm-sleep");
    assert!(rt.state.ytm.picker.is_none());
    testing::tap(&mut rt, "ytm-sleep");
    testing::tap(&mut rt, "ytm-pick-0");
    assert!(rt.state.ytm.sleep.is_none());
    // Without a timer there is nothing to turn off.
    testing::tap(&mut rt, "ytm-sleep");
    assert!(rt.find("ytm-pick-0").is_none());
}
