use crate::*;
use margo_app::ytm::touch::Picker;
use margo_app::ytm::*;
use serde_json::json;

#[test]
fn filter_and_history_keep_original_library_indices() {
    let mut s = init();
    let m = &mut s.ytm;
    m.open = true;
    m.account = true;
    m.show_home("");
    m.library_tab = LibraryTab::Artists;
    m.library();
    m.receive(json!({"request":m.request,"rows":[
        {"id":"1","title":"Other","list":true,"artist_page":true},
        {"id":"2","title":"Bjørn","artist":"Studio","list":true,"artist_page":true}
    ]}));
    m.library_query = rune::TextEdit::new("STU bjØ");
    assert_eq!(m.matches(), vec![1]);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-keyboard");
    testing::tap(&mut rt, "ytm-card-1");
    assert_eq!(rt.state.ytm.heading, "Bjørn");
    testing::tap(&mut rt, "ytm-nav-left");
    assert!(rt.state.ytm.local_search());
    assert_eq!(rt.state.ytm.input().text, "STU bjØ");
    testing::tap(&mut rt, "ytm-nav-right");
    assert_eq!(rt.state.ytm.heading, "Bjørn");
    let m = &mut rt.state.ytm;
    m.navigate(false);
    m.receive(json!({"request":m.request,"rows":[{"title":"Elsewhere"}]}));
    assert_eq!(m.matches(), [] as [usize; 0]);
    rt.invalidate();
    rt.frame(0.06);
    testing::tap(&mut rt, "ytm-reset-search");
    assert_eq!(rt.state.ytm.matches(), vec![0]);
    let old = rt.state.ytm.request;
    testing::tap(&mut rt, "ytm-nav-refresh");
    assert!(rt.state.ytm.request > old && rt.state.ytm.forward.len() == 1);
    testing::tap(&mut rt, "ytm-tab-Albums");
    assert!(rt.state.ytm.forward.is_empty());
    testing::tap(&mut rt, "ytm-sidebar");
    assert_eq!(rt.state.ytm.named, Some(true));
}

#[test]
fn library_tabs_ignore_stale_requests_and_open_artists() {
    let mut s = init();
    library_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-tab-Playlists");
    testing::tap(&mut rt, "ytm-tab-Albums");
    let albums = rt.state.ytm.request;
    testing::tap(&mut rt, "ytm-tab-Artists");
    let m = &mut rt.state.ytm;
    m.receive(json!({"request":albums,"rows":[{"title":"old"}]}));
    m.receive(json!({"epoch":m.epoch,"saved":[{"title":"playlist"}]}));
    assert!(m.busy && m.rows.is_empty());
    m.receive(json!({"request":m.request,"rows":[{"title":"artist","id":"a","artist_page":true,"list":true}]}));
    m.choose(0);
    assert!(m.collection && m.heading == "artist");
    m.receive(json!({"switched":true}));
    assert!(m.in_library() && m.saved.is_empty() && m.fetching);
}

#[test]
fn choose_channel_in_music_settings() {
    let mut s = init();
    channels_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-change-channel");
    assert!(rt.state.ytm.settings);
    testing::tap(&mut rt, "ytm-channel-trigger");
    for _ in 0..5 {
        rt.frame(0.06);
    }
    assert_eq!(rt.state.ytm.picker, Some(Picker::Channel));
    testing::tap(&mut rt, "ytm-picker-cancel");
    assert!(rt.state.ytm.picker.is_none() && !rt.state.ytm.switching);
    testing::tap(&mut rt, "ytm-channel-trigger");
    rt.frame(0.06);
    testing::tap(&mut rt, "ytm-pick-1");
    assert!(rt.state.ytm.picker.is_none());
    assert!(rt.state.ytm.switching);
    rt.state.ytm.receive(json!({"switched":true}));
    assert!(!rt.state.ytm.settings && rt.state.ytm.fetching && rt.state.ytm.channels.is_empty());
}

#[test]
fn touch_settings_rows_toggle() {
    let mut s = init();
    settings_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "settings-Playback");
    let before = rt.state.ytm.prefs.skip;
    testing::tap(&mut rt, "ytm-skip");
    assert_ne!(before, rt.state.ytm.prefs.skip);
}

#[test]
fn music_empty_actions_and_library_sync() {
    let mut s = init();
    empty_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-empty-action");
    assert!(rt.state.ytm.keys);
    rt.state.ytm.account = false;
    rt.state.ytm.library();
    rt.invalidate();
    rt.frame(0.016);
    testing::tap(&mut rt, "ytm-empty-action");
    let m = &mut rt.state.ytm;
    assert!(m.login);
    m.receive(json!({"account":true}));
    assert!(m.busy && m.fetching);
    m.receive(json!({"epoch":m.epoch,"saved":null}));
    assert!(m.library_failed && !m.busy);
    rt.invalidate();
    rt.frame(0.016);
    testing::tap(&mut rt, "ytm-empty-action");
    let m = &mut rt.state.ytm;
    assert!(m.fetching);
    m.receive(json!({"epoch":m.epoch,"saved":[]}));
    assert!(!m.library_failed && !m.busy && m.notice.is_empty());
}

#[test]
fn music_buttons_work_without_toggling_now_playing() {
    let mut s = init();
    scene(&mut s);
    s.ytm.account = true;
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-shuffle");
    assert!(rt.state.ytm.shuffle);
    testing::tap(&mut rt, "ytm-repeat");
    assert!(rt.state.ytm.repeat == Repeat::All);
    testing::tap(&mut rt, "ytm-heart");
    assert!(rt.state.ytm.ratings["0"].pending && !rt.state.ytm.expanded);
    testing::tap(&mut rt, "ytm-liked");
    assert!(rt.state.ytm.liked_view && rt.state.ytm.busy);
}

#[test]
fn responsive_player_controls() {
    for (cols, rows, extra) in [
        (4, 3, false),
        (9, 3, true),
        (12, 6, true),
        (24, 4, true),
        (24, 8, true),
    ] {
        let mut s = init();
        widget_scene(&mut s);
        s.ytm.account = true;
        s.layouts[0][0] = layout::music_sample(0, 0, cols, rows);
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        for key in ["ytm-tile-shuffle", "ytm-tile-repeat", "ytm-tile-heart"] {
            assert_eq!(rt.find(key).is_some(), extra, "{key} for {cols}x{rows}");
            if extra {
                testing::tap(&mut rt, key)
            }
        }
        assert!(!rt.state.ytm.open);
        if extra {
            assert!(rt.state.ytm.shuffle && rt.state.ytm.repeat == Repeat::All);
            assert!(rt.state.ytm.ratings["preview"].pending)
        }
        testing::tap(&mut rt, "ytm-tile-play");
        assert_eq!(rt.state.ytm.ms, 47000);
    }
}

#[test]
fn widget_restores_cover_and_plays_without_opening_browser() {
    let mut s = init();
    widget_scene(&mut s);
    s.ytm.prepare();
    assert!(s.ytm.cover.is_some() && !s.ytm.open && !s.ytm.home_loaded);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-tile-play");
    assert!(!rt.state.ytm.open && rt.state.ytm.playback == Playback::Loading);
    assert_eq!(rt.state.ytm.ms, 47000);
    rt.state.ytm.receive(json!({"g":1,"state":"playing"}));
    rt.frame(0.016);
    testing::tap(&mut rt, "ytm-tile-play");
    assert!(rt.state.ytm.playback == Playback::Paused && !rt.state.ytm.open)
}

#[test]
fn restored_player_bar_resumes_on_tap() {
    let mut s = init();
    let m = &mut s.ytm;
    m.open = true;
    m.receive(json!({"resume":[{"id":"one","len":300,"title":"First song"},{"id":"two","len":240,"title":"Second song"}],"index":1,"ms":32700,"source":"Saved playlist"}));
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-play");
    let m = &rt.state.ytm;
    assert!(m.playback == Playback::Loading);
    assert_eq!(m.ms, 32700);
    assert_eq!(m.index, 1);
    assert!(!m.expanded);
}

#[test]
fn imprecise_taps_still_hit() {
    // Off-center by almost half of the smallest target, above and below.
    let tap = |scene: fn(&mut Deck), key: &str, dy: f32| {
        let mut s = init();
        scene(&mut s);
        let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
        rt.frame(0.);
        rt.frame(0.5);
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("{key}"));
        rt.pointer_down(x, y + dy);
        rt.pointer_up(x, y + dy);
        rt.frame(0.016);
        rt
    };
    for dy in [-30., 30.] {
        let rt = tap(channel_settings_scene, "ytm-channel-trigger", dy);
        assert_eq!(rt.state.ytm.picker, Some(Picker::Channel));
        let rt = tap(channel_picker_scene, "ytm-pick-1", dy);
        assert!(rt.state.ytm.picker.is_none() && rt.state.ytm.switching);
        let rt = tap(channel_picker_scene, "ytm-picker-cancel", dy);
        assert!(rt.state.ytm.picker.is_none() && !rt.state.ytm.switching);
        let rt = tap(discord_picker_scene, "ytm-pick-2", dy);
        assert_eq!(discord::value(&rt.state.ytm.prefs.discord.card, 1), "album");
        let rt = tap(settings_scene, "ytm-logout", dy);
        assert!(rt.state.ytm.confirm);
    }
}

#[test]
fn logout_requires_confirmation() {
    let mut s = init();
    settings_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    testing::tap(&mut rt, "ytm-logout");
    assert!(rt.state.ytm.confirm && rt.state.ytm.account);
    testing::tap(&mut rt, "ytm-cancel");
    assert!(!rt.state.ytm.confirm && rt.state.ytm.account);
}
