use crate::*;
use margo_app::ytm::touch::Picker;
use margo_app::ytm::*;

#[test]
fn touch_fields_and_member_menu() {
    let mut s = init();
    discord_scene(&mut s);
    s.ytm.queue.clear();
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    let (_, input_y) = rt.find("discord-name").unwrap();
    let (_, apply_y) = rt.find("discord-apply").unwrap();
    assert!((input_y - apply_y).abs() < 1.);
    testing::tap(&mut rt, "discord-0-trigger");
    assert_eq!(rt.state.ytm.picker, Some(Picker::Discord(0)));
    rt.frame(0.06);
    testing::tap(&mut rt, "ytm-pick-2");
    assert_eq!(rt.state.ytm.prefs.discord.card.status, "line2");
    assert!(rt.state.ytm.picker.is_none());
}

#[test]
fn sidebar_and_privacy_switches() {
    let mut s = init();
    settings_scene(&mut s);
    let mut rt = rune::Runtime::new(s, overlay, (2560., 720.), rune::Env::new(true, 1.));
    rt.frame(0.);
    // Discord is the last row and needs a scroll while the player bar is open.
    let (x, y) = rt.find("ytm-settings-list").unwrap();
    rt.wheel(x, y, -400.);
    for _ in 0..60 {
        rt.frame(0.016);
    }
    for key in ["settings-Discord", "discord-enabled", "discord-private"] {
        testing::tap(&mut rt, key);
    }
    assert!(rt.state.ytm.prefs.discord.enabled && rt.state.ytm.prefs.discord.hide_details);
    testing::tap(&mut rt, "ytm-close-settings");
    assert!(!rt.state.ytm.settings);
}
