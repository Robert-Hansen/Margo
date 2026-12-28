//! What sorts of widgets there are, and the search for them.
use super::*;
use layout::DETAILS;
use layout::name;
use used::Service;

/// What there is room for on the open screen. Its widgets are worked out.
pub const FITS: usize = 0;
pub const OFTEN: usize = 1;
pub const TIME: usize = 2;
pub const MEDIA: usize = 3;
pub const CONTROLS: usize = 4;
pub const CALLS: usize = 5;
pub const NOTES: usize = 6;
pub const COMPUTER: usize = 7;
pub const CHARTS: usize = 8;
pub const WEATHER: usize = 9;
pub const ONLINE: usize = 10;
pub const FITNESS: usize = 11;
pub const DEVELOPERS: usize = 12;
pub const TWITCH: usize = 13;
pub const UNIFI: usize = 14;
pub const YOUTUBE: usize = 15;
pub const GITHUB: usize = 16;
pub const STREAMING: usize = 17;
pub const HOME: usize = 18;
pub const NETWORK: usize = 19;
pub const ALL: usize = 20;
/// Groups that go across the others: a service, or what several of them are for. In the window
/// they are tags, and more than one can be on.
pub const TAGS: std::ops::Range<usize> = TWITCH..ALL;
/// The groups under the screen in the main window.
pub const SHELF: [usize; 6] = [FITS, TIME, MEDIA, COMPUTER, CALLS, ONLINE];
pub const GROUPS: &[(&str, &[usize])] = &[
    (id!("widgets-in-fits"), &[]),
    (
        id!("widgets-in-often"),
        &[
            kinds::CLOCK_FACE,
            kinds::WEATHER,
            kinds::RAIN,
            kinds::POWER,
            kinds::EVENTS,
            kinds::MIXER,
            kinds::TIMERS,
            kinds::MACRO,
            kinds::FOLDER,
            kinds::LIGHTS,
            kinds::HOUSE,
            kinds::OBS,
            kinds::OPEN_APPS,
            kinds::SHARES,
            kinds::TWITCH_LIVE,
            kinds::TWITCH_CHAT,
            kinds::UNIFI_INTERNET,
            kinds::UNIFI_CAMERAS,
            kinds::WEEK,
            kinds::SENSORS,
            kinds::CALENDAR,
            kinds::APP_DETAILS,
            kinds::MEMORY_BLOCKS,
            kinds::RESOURCE_TRENDS,
            kinds::TRAFFIC,
            kinds::MEMORY_SPLIT,
            kinds::IMAGE,
            kinds::FOCUS,
            kinds::KEYBOARD,
            kinds::STOCK,
            kinds::RSS,
            kinds::OWN,
            kinds::CHECKLIST,
            kinds::MESSAGES,
            kinds::DAY,
        ],
    ),
    (
        id!("widgets-in-time"),
        &[
            kinds::CLOCK_FACE,
            kinds::CLOCK,
            kinds::TIMERS,
            kinds::EVENTS,
            kinds::WORLD_CLOCK,
            kinds::BINARY_CLOCK,
            kinds::CALENDAR,
            kinds::WEEK,
            kinds::CHRONOGRAPH,
            kinds::COUNTDOWN,
            kinds::PROGRESS,
            kinds::FOCUS,
            kinds::DEADLINE,
            kinds::DAY,
        ],
    ),
    (
        id!("widgets-in-media"),
        &[
            kinds::MUSIC,
            kinds::LYRICS,
            kinds::NOW_PLAYING,
            kinds::MIXER,
            kinds::VOLUME,
            kinds::TRANSPORT,
            kinds::MUTE,
            kinds::SWITCH_AUDIO,
            kinds::MIXER_LEVELS,
            kinds::IMAGE,
            kinds::SLIDESHOW,
            kinds::TEMPO,
        ],
    ),
    (
        id!("widgets-in-controls"),
        &[
            kinds::FOLDER,
            kinds::MACRO,
            kinds::LIGHTS,
            kinds::HOUSE,
            kinds::LAUNCH,
            kinds::SCREEN_JUMP,
            kinds::TOUCHPAD,
            kinds::KEYBOARD,
            kinds::NOTIFICATIONS,
            kinds::MUTE,
            kinds::SWITCH_AUDIO,
        ],
    ),
    (
        id!("widgets-in-calls"),
        &[
            kinds::DISCORD,
            kinds::OBS,
            kinds::TWITCH_CHAT,
            kinds::TWITCH_STREAM,
            kinds::TWITCH_EVENTS,
            kinds::TWITCH_ASK,
            kinds::TWITCH_ADS,
            kinds::TWITCH_RAID,
            kinds::MUTE,
            kinds::VOLUME,
            kinds::SWITCH_AUDIO,
            kinds::LIGHTS,
            kinds::HOUSE,
            kinds::MESSAGES,
        ],
    ),
    (
        id!("widgets-in-notes"),
        &[
            kinds::EVENTS,
            kinds::CHECKLIST,
            kinds::NOTE,
            kinds::CLIPBOARD,
            kinds::DEADLINE,
            kinds::CALENDAR,
        ],
    ),
    (
        id!("widgets-in-computer"),
        &[
            kinds::OPEN_APPS,
            kinds::APP_DETAILS,
            kinds::SHARES,
            kinds::MEMORY_BLOCKS,
            kinds::BUSIEST,
            kinds::ONE_APP,
            kinds::STUCK,
            kinds::APP_ICONS,
            kinds::SENSORS,
            kinds::SENSOR_LIST,
            kinds::GAME,
            kinds::LAG,
            kinds::RACE,
            kinds::BATTERIES,
            kinds::RESOURCES,
            kinds::PROCESSOR,
            kinds::MEMORY,
            kinds::SYSTEM,
            kinds::UPTIME,
            kinds::BATTERY,
            kinds::NETWORK,
            kinds::DRIVES,
            kinds::DRIVE_COMPARISON,
            kinds::THREADS,
            kinds::ACTIVITY,
        ],
    ),
    (
        id!("common-charts"),
        &[
            kinds::CUSTOM_CHART,
            kinds::RESOURCE_TRENDS,
            kinds::TRAFFIC,
            kinds::DRIVE_COMPARISON,
            kinds::MEMORY_SPLIT,
            kinds::TOP_THREADS,
            kinds::LOAD_RANGE,
            kinds::LOAD_TIMELINE,
            kinds::LOAD_HISTOGRAM,
            kinds::THREAD_SPREAD,
            kinds::LOAD_CORRELATION,
            kinds::TRAFFIC_SPLIT,
            kinds::SPEED_PEAKS,
            kinds::THERMAL,
            kinds::GPU_HEAT,
            kinds::MIXER_LEVELS,
            kinds::THREADS,
            kinds::RESOURCES,
            kinds::ACTIVITY,
            kinds::TEMPERATURE,
            kinds::SENSORS,
            kinds::PROGRESS,
        ],
    ),
    (
        id!("widgets-in-weather"),
        &[
            kinds::WEATHER,
            kinds::RAIN,
            kinds::TEMPERATURE,
            kinds::DAYLIGHT,
            kinds::WIND,
            kinds::AIR,
        ],
    ),
    (
        id!("widgets-in-online"),
        &[
            kinds::RSS,
            kinds::OWN,
            kinds::STOCK,
            kinds::CRYPTO,
            kinds::EXCHANGE,
            kinds::WEATHER,
            kinds::RAIN,
            kinds::POWER,
            kinds::EVENTS,
            kinds::TWITCH_LIVE,
            kinds::TWITCH_CHANNEL,
            kinds::TWITCH_CHAT,
            kinds::UNIFI_INTERNET,
            kinds::UNIFI_EQUIPMENT,
            kinds::UNIFI_DEVICES,
            kinds::UNIFI_NEW,
            kinds::UNIFI_GUEST,
            kinds::UNIFI_PORTS,
            kinds::UNIFI_BELL,
            kinds::UNIFI_CAMERAS,
            kinds::UNIFI_HOME,
            kinds::UNIFI_ROOMS,
        ],
    ),
    (
        id!("widgets-in-fitness"),
        &[
            kinds::GAME,
            kinds::WATER,
            kinds::REST,
            kinds::SCOREBOARD,
            kinds::TEMPO,
            kinds::COIN,
            kinds::DICE,
            kinds::COUNTER,
        ],
    ),
    (
        id!("widgets-in-developers"),
        &[
            kinds::AGENTS,
            kinds::REPOSITORY,
            kinds::CI,
            kinds::RELEASES,
            kinds::PULLS,
            kinds::NPM,
            kinds::RSS,
            kinds::OWN,
        ],
    ),
    (
        id!("widgets-in-twitch"),
        &[
            kinds::TWITCH_LIVE,
            kinds::TWITCH_CHAT,
            kinds::TWITCH_CHANNEL,
            kinds::TWITCH_STREAM,
            kinds::TWITCH_EVENTS,
            kinds::TWITCH_ASK,
            kinds::TWITCH_ADS,
            kinds::TWITCH_RAID,
        ],
    ),
    (
        id!("widgets-in-unifi"),
        &[
            kinds::UNIFI_INTERNET,
            kinds::UNIFI_EQUIPMENT,
            kinds::UNIFI_DEVICES,
            kinds::UNIFI_NEW,
            kinds::UNIFI_GUEST,
            kinds::UNIFI_PORTS,
            kinds::UNIFI_BELL,
            kinds::UNIFI_CAMERAS,
            kinds::UNIFI_HOME,
            kinds::UNIFI_ROOMS,
        ],
    ),
    (id!("widgets-in-youtube"), &[kinds::MUSIC, kinds::LYRICS]),
    (
        id!("widgets-in-github"),
        &[kinds::REPOSITORY, kinds::CI, kinds::RELEASES, kinds::PULLS],
    ),
    (
        id!("widgets-in-streaming"),
        &[
            kinds::OBS,
            kinds::TWITCH_STREAM,
            kinds::TWITCH_CHAT,
            kinds::TWITCH_EVENTS,
            kinds::TWITCH_ASK,
            kinds::TWITCH_ADS,
            kinds::TWITCH_RAID,
        ],
    ),
    (
        id!("widgets-in-home"),
        &[
            kinds::LIGHTS,
            kinds::HOUSE,
            kinds::UNIFI_HOME,
            kinds::UNIFI_ROOMS,
            kinds::UNIFI_BELL,
            kinds::UNIFI_CAMERAS,
        ],
    ),
    (
        id!("widgets-in-network"),
        &[
            kinds::NETWORK,
            kinds::LAG,
            kinds::TRAFFIC,
            kinds::TRAFFIC_SPLIT,
            kinds::SPEED_PEAKS,
            kinds::UNIFI_INTERNET,
            kinds::UNIFI_EQUIPMENT,
            kinds::UNIFI_DEVICES,
            kinds::UNIFI_NEW,
            kinds::UNIFI_GUEST,
            kinds::UNIFI_PORTS,
        ],
    ),
    (id!("widgets-in-all"), &[]),
];

pub fn catalog() -> impl Iterator<Item = usize> {
    (0..DETAILS.len()).filter(|&i| i != kinds::EMPTY && i != kinds::SENSOR_VALUES)
}

/// Every widget, those that are used often first.
fn ranked() -> impl Iterator<Item = usize> {
    let often = GROUPS[OFTEN].1;
    let rest = catalog().filter(|id| !often.contains(id));
    often.iter().copied().chain(rest)
}

pub fn title(category: usize) -> &'static str {
    language::text(GROUPS[category].0)
}

pub fn group(s: &Deck, category: usize) -> Vec<usize> {
    match category {
        FITS => {
            let room = layout::Room::of(&s.layouts[s.page], s.tall);
            ranked().filter(|&id| room.takes(id, s.tall)).collect()
        }
        ALL => {
            let mut list: Vec<_> = catalog().collect();
            list.sort_by_key(|&id| name(id));
            list
        }
        _ => GROUPS[category].1.to_vec(),
    }
}

/// The widgets of a group, or those that match what is written in the search.
pub fn results(s: &Deck, category: usize) -> Vec<usize> {
    let query = s.search.text.trim().to_lowercase();
    if query.is_empty() {
        return group(s, category);
    }
    let mut list: Vec<_> = catalog()
        .filter(|&id| {
            let mut terms = format!("{} {}", name(id), language::text(DETAILS[id]));
            for &(group, members) in GROUPS {
                if members.contains(&id) {
                    terms.push(' ');
                    terms.push_str(language::text(group))
                }
            }
            let terms = terms.to_lowercase();
            query.split_whitespace().all(|word| terms.contains(word))
        })
        .collect();
    list.sort_by_key(|&id| (!name(id).to_lowercase().starts_with(&query), name(id)));
    list
}

/// The same, but only what has every tag that is on.
pub fn tagged(s: &Deck) -> Vec<usize> {
    let mut list = results(s, s.edit.category);
    list.retain(|id| s.edit.tags.iter().all(|&tag| GROUPS[tag].1.contains(id)));
    list
}

/// The tags that are on, and those that some of these widgets have.
pub fn tags(s: &Deck, list: &[usize]) -> Vec<usize> {
    // Nobody looks for a service among a few favourites only, so there every tag is offered.
    let all = s.edit.category == OFTEN && !searching(s);
    let some = |tag: usize| all || list.iter().any(|id| GROUPS[tag].1.contains(id));
    TAGS.filter(|&tag| s.edit.tags.contains(&tag) || some(tag))
        .collect()
}

/// Turns a tag on or off. From the widgets that are used often it goes on to all of them.
pub fn toggle(s: &mut Deck, tag: usize) {
    let before = s.edit.tags.len();
    s.edit.tags.retain(|t| *t != tag);
    if s.edit.tags.len() == before {
        s.edit.tags.push(tag);
        if s.edit.category == OFTEN {
            s.edit.category = ALL
        }
    }
}

/// What a widget belongs to: its tags, then its other groups.
pub fn of(kind: usize) -> impl Iterator<Item = usize> {
    TAGS.chain(TIME..TWITCH)
        .filter(move |&i| GROUPS[i].1.contains(&kind))
}

/// Shows everything in a group or with a tag.
pub fn show(s: &mut Deck, group: usize) {
    s.search = rune::TextEdit::new("");
    if TAGS.contains(&group) {
        s.edit.category = ALL;
        s.edit.tags = vec![group]
    } else {
        s.edit.category = group;
        s.edit.tags.clear()
    }
}

/// The groups under the screen, with those of the services that the person connected.
pub fn shelf(s: &Deck) -> Vec<usize> {
    let used = &s.links.lock().unwrap().used;
    let own = [
        (TWITCH, used.has(Service::Twitch)),
        (UNIFI, used.has(Service::Unifi)),
    ];
    let own = own.into_iter().filter(|(_, on)| *on).map(|(i, _)| i);
    SHELF.into_iter().chain(own).collect()
}

pub fn searching(s: &Deck) -> bool {
    !s.search.text.trim().is_empty()
}

pub fn search(s: &Deck, k: &Kit) -> El {
    let mut field = controls::field(t!("widgets-search"), &s.search)
        .placeholder(t!("widgets-search"))
        .leading(icons::symbol("search", 16., ui(0.76)))
        .height(36.)
        .on_edit(|s: &mut Deck| &mut s.search);
    if searching(s) {
        field = controls::clearable(field, t!("common-clear-search"), "widget-search", |s| {
            s.search = Default::default()
        });
    }
    field.build(k).key("widget-search")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_widget_has_a_topic_and_is_searchable() {
        let mut s = init();
        for id in catalog() {
            assert!(
                GROUPS[TIME..].iter().any(|g| g.1.contains(&id)),
                "{}",
                name(id)
            );
            s.search = rune::TextEdit::new(name(id));
            assert!(results(&s, OFTEN).contains(&id));
        }
        for &(_, ids) in GROUPS {
            for (i, &id) in ids.iter().enumerate() {
                assert!(catalog().any(|k| k == id) && !ids[..i].contains(&id));
            }
        }
        s.search = rune::TextEdit::new("chart upload");
        assert!(results(&s, OFTEN).contains(&kinds::TRAFFIC));
    }

    #[test]
    fn tags_narrow_the_list() {
        let mut s = init();
        show(&mut s, UNIFI);
        assert_eq!(tagged(&s).len(), 10);
        // Only tags that lead somewhere are offered.
        assert_eq!(tags(&s, &tagged(&s)), [UNIFI, HOME, NETWORK]);
        s.edit.tags.push(HOME);
        let both = tagged(&s);
        assert!(both.contains(&kinds::UNIFI_ROOMS) && both.len() == 4);
        // They also narrow a search, and a topic ends them.
        s.search = rune::TextEdit::new("doorbell");
        assert!(tagged(&s).contains(&kinds::UNIFI_BELL));
        show(&mut s, TIME);
        assert!(s.edit.tags.is_empty() && !searching(&s));
        let all: Vec<_> = of(kinds::UNIFI_BELL).collect();
        assert_eq!(all, [UNIFI, HOME, ONLINE]);
        for id in catalog() {
            assert_eq!(kinds::is_twitch(id), GROUPS[TWITCH].1.contains(&id));
            assert_eq!(kinds::is_unifi(id), GROUPS[UNIFI].1.contains(&id));
        }
    }

    #[test]
    fn a_tag_leads_from_often_used_to_everything() {
        let mut s = init();
        s.edit.category = OFTEN;
        assert!(tags(&s, &tagged(&s)).into_iter().eq(TAGS));
        toggle(&mut s, TWITCH);
        assert_eq!(tagged(&s).len(), 8);
        toggle(&mut s, TWITCH);
        assert!(s.edit.tags.is_empty() && s.edit.category == ALL);
        // A topic stays, and shows what it has of it.
        show(&mut s, CALLS);
        toggle(&mut s, TWITCH);
        assert_eq!((s.edit.category, tagged(&s).len()), (CALLS, 6));
    }

    #[test]
    fn the_name_of_a_service_finds_all_of_it() {
        let mut s = init();
        for (word, group) in [("unifi", UNIFI), ("twitch", TWITCH)] {
            s.search = rune::TextEdit::new(word);
            let found = results(&s, OFTEN);
            assert!(GROUPS[group].1.iter().all(|id| found.contains(id)));
        }
    }

    #[test]
    fn a_connected_service_is_under_the_screen() {
        let s = init();
        *s.links.lock().unwrap() = Default::default();
        assert_eq!(shelf(&s), SHELF);
        s.links.lock().unwrap().used.add(Service::Unifi);
        assert_eq!(shelf(&s).last(), Some(&UNIFI));
    }

    #[test]
    fn what_fits_can_be_added() {
        let mut s = init();
        s.layouts[0] = vec![layout::placed(kinds::IMAGE, 0, 0, 38, 12)];
        let list = results(&s, FITS);
        assert!(list.contains(&kinds::CLOCK_FACE) && list.len() < catalog().count());
        for id in list {
            let before = s.layouts[0].clone();
            layout::add(&mut s, id);
            assert_eq!(s.layouts[0].len(), 2, "{}", name(id));
            s.layouts[0] = before;
        }
        s.layouts[0] = vec![layout::placed(kinds::IMAGE, 0, 0, 48, 12)];
        assert!(results(&s, FITS).is_empty());
    }
}
