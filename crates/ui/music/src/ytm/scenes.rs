//! Scenes for pictures and tests.
use super::*;

pub fn widget_scene(s: &mut Deck) {
    music::scene(s);
    s.layouts[0][0].kind = KIND;
    s.layouts[0][0].mode = 1;
    s.ytm.restore(&json!({"resume":[{"id":"preview","title":"Clair de lune","artist":"Solo piano","len":220}],"index":0,"ms":47000}));
    s.ytm.cover = Some(
        rune::ImageCache::new(std::sync::Arc::new(|| {}))
            .load(logo::DARK)
            .pixels()
            .clone(),
    );
}

pub fn widget_sizes(s: &mut Deck) {
    widget_scene(s);
    s.ytm.account = true;
    s.ytm.shuffle = true;
    s.ytm.repeat = Repeat::One;
    s.ytm.ratings.entry("preview".into()).or_default().liked = true;
    s.layouts[0] = [
        (0, 0, 4, 3),
        (4, 0, 9, 3),
        (13, 0, 11, 4),
        (24, 0, 24, 4),
        (0, 4, 4, 3),
        (4, 4, 8, 7),
        (12, 4, 12, 6),
        (24, 4, 24, 8),
    ]
    .into_iter()
    .map(|(x, y, w, h)| {
        let mut item = layout::music_sample(x, y, w, h);
        if y == 4 && x < 12 {
            item.mode = 0;
        }
        item
    })
    .collect()
}

pub fn search_scene(s: &mut Deck) {
    channels_scene(s);
    let m = &mut s.ytm;
    m.library_tab = LibraryTab::Artists;
    m.visit("artists", "", "Library");
    m.rows = vec![Item {
        title: "Artist".into(),
        list: true,
        artist_page: true,
        ..Default::default()
    }];
    m.library_query = rune::TextEdit::new("Piano");
}

pub fn library_scene(s: &mut Deck) {
    let m = &mut s.ytm;
    m.open = true;
    m.account = true;
    m.library();
    m.library_tab = LibraryTab::Albums;
}

pub fn channel_settings_scene(s: &mut Deck) {
    channels_scene(s);
    s.ytm.settings = true;
    s.ytm.category = Category::Account;
}

pub fn channel_picker_scene(s: &mut Deck) {
    channel_settings_scene(s);
    s.ytm.picker = Some(Picker::Channel);
}

pub fn discord_picker_scene(s: &mut Deck) {
    discord_scene(s);
    s.ytm.picker = Some(Picker::Discord(1));
}

pub fn playback_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Playback;
}

pub fn sound_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Sound;
}

pub fn equalizer_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Equalizer;
    s.ytm.prefs.eq = sound::PRESETS[1].1;
}

pub fn stats_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Stats;
    stats::sample(&mut s.ytm);
}

pub fn sleep_scene(s: &mut Deck) {
    sleeping_scene(s);
    s.ytm.picker = Some(Picker::Sleep);
}

pub fn sleeping_scene(s: &mut Deck) {
    scene(s);
    s.ytm.set_sleep(2);
}

pub fn menu_scene(s: &mut Deck) {
    scene(s);
    let m = &mut s.ytm;
    for t in &mut m.rows {
        t.artist_id = Some("artist".into());
        t.album_id = Some("album".into());
    }
    m.hold(menu::Place::Row(1));
    m.account = true;
    m.saved = ["Evening", "Road trip"]
        .map(|title| Item {
            id: title.into(),
            title: title.into(),
            list: true,
            ..Default::default()
        })
        .into();
}

/// The menu with its longest names: a rated song of the queue.
pub fn queue_menu_scene(s: &mut Deck) {
    menu_scene(s);
    let m = &mut s.ytm;
    m.hold(menu::Place::Queue(m.index + 1));
    // Without the engine a picture forgets the account.
    m.account = true;
    if let Some(held) = &m.held {
        let rating = m.ratings.entry(held.item.rating_key().into()).or_default();
        (rating.liked, rating.disliked) = (true, true);
    }
}

pub fn add_scene(s: &mut Deck) {
    menu_scene(s);
    s.ytm.picker = Some(Picker::AddTo);
}

pub fn erase_scene(s: &mut Deck) {
    stats_scene(s);
    s.ytm.picker = Some(Picker::EraseStats);
}

pub fn lyrics_settings_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Lyrics;
}

pub fn channels_scene(s: &mut Deck) {
    library_scene(s);
    s.ytm.receive(json!({"channels":[{"name":"Personal","handle":"@personal","active":true,"page":null},{"name":"Studio","handle":"@studio","active":false,"page":"example"}],"channel_epoch":1}));
}

pub fn empty_scene(s: &mut Deck) {
    let m = &mut s.ytm;
    m.open = true;
    m.account = true;
    m.heading = "Liked Music".into();
    m.liked_view = true;
    m.collection = true;
}

pub fn likes_scene(s: &mut Deck) {
    scene(s);
    let m = &mut s.ytm;
    m.account = true;
    m.ratings.entry("0".into()).or_default().liked = true;
    m.shuffle = true;
    m.repeat = Repeat::One;
}

pub fn discord_fields_scene(s: &mut Deck) {
    discord_scene(s);
    s.ytm.queue.clear();
    s.ytm.playback = Playback::Idle;
}

pub fn appearance_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Appearance;
    s.ytm.prefs.appearance.drift = true;
}

pub fn content_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Content;
}

pub fn discord_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.category = Category::Discord;
}

pub fn settings_scene(s: &mut Deck) {
    scene(s);
    s.ytm.settings = true;
    s.ytm.category = Category::Account;
    s.ytm.account = true;
}

pub fn confirm_scene(s: &mut Deck) {
    settings_scene(s);
    s.ytm.confirm = true;
}

pub fn loading_scene(s: &mut Deck) {
    scene(s);
    s.ytm.rows.clear();
    s.ytm.busy = true;
    s.ytm.heading = "Home".into();
}

pub fn timed_scene(s: &mut Deck) {
    scene(s);
    let m = &mut s.ytm;
    m.expanded = true;
    m.lyrics = Some(String::new());
    m.ms = 47100;
    m.timed = [
        "The first line fades away",
        "This line follows the music",
        "Another line is coming up",
        "The next verse begins",
        "The chorus returns",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, l)| (43000 + i as u64 * 3000, l.into()))
    .collect();
}

/// Songs with made-up names, `from` tells them from those of another list.
fn songs(from: usize, names: &[&str], by: &str, section: &str) -> Vec<Item> {
    let song = |(i, title): (usize, &&str)| Item {
        id: format!("song-{}", from + i),
        title: title.to_string(),
        artist: by.into(),
        len: 170 + (i as u64 * 47) % 160,
        section: section.into(),
        ..Default::default()
    };
    names.iter().enumerate().map(song).collect()
}

fn lists(names: &[&str], by: &str, section: &str) -> Vec<Item> {
    let list = |title: &&str| Item {
        id: title.to_string(),
        title: title.to_string(),
        artist: by.into(),
        section: section.into(),
        list: true,
        ..Default::default()
    };
    names.iter().map(list).collect()
}

/// Opens a page as if the engine had answered.
fn page_scene(s: &mut Deck, op: &'static str, title: &str, rows: Vec<Item>) {
    scene(s);
    let m = &mut s.ytm;
    m.visit("home", "", "Home");
    m.visit(op, title, title);
    m.heading = title.into();
    m.collection = op != "home";
    m.rows = rows;
}

pub fn album_scene(s: &mut Deck) {
    let names = [
        "First light",
        "Slow river",
        "The window seat",
        "Paper boats",
        "Clair de lune",
        "Northbound",
        "A longer way home, with rain on the roof and nobody in a hurry",
        "Halfway",
        "Snow on the line",
        "Late trains",
        "Quiet hours",
        "Last light",
    ];
    page_scene(
        s,
        "album",
        "Evening piano",
        songs(10, &names, "Solo piano", ""),
    );
    let m = &mut s.ytm;
    m.front = Some(Front {
        title: "Evening piano".into(),
        by: "Solo piano".into(),
        year: "2024".into(),
        cover: None,
    });
    m.queue = m.rows.clone();
    m.index = 1;
    m.source = "Evening piano".into();
}

pub fn home_scene(s: &mut Deck) {
    let quick = [
        "First light",
        "Slow river",
        "Paper boats",
        "Northbound",
        "Halfway",
        "Late trains",
        "Quiet hours",
        "Last light",
    ];
    let mut rows = songs(10, &quick, "Solo piano", "Quick picks");
    let mixes = ["Evening piano", "Rainy day", "Deep focus", "Road trip"];
    rows.extend(lists(&mixes, "Playlist", "Mixed for you"));
    let albums = ["Nocturnes", "Morning coffee", "City at night", "Open water"];
    rows.extend(lists(&albums, "Album", "Listen again"));
    page_scene(s, "home", "Home", rows);
    s.ytm.chips = [
        "Relax", "Focus", "Energise", "Workout", "Commute", "Party", "Romance", "Sad", "Sleep",
    ]
    .map(|t| (t.to_string(), t.to_lowercase()))
    .into();
}

pub fn artist_scene(s: &mut Deck) {
    let top = [
        "First light",
        "Slow river",
        "Paper boats",
        "Northbound",
        "Halfway",
    ];
    let mut rows = songs(10, &top, "Solo piano", "Top songs");
    let albums = ["Evening piano", "Nocturnes", "Open water", "Morning coffee"];
    rows.extend(lists(&albums, "2024", "Albums"));
    rows.extend(lists(&["Slow river", "Halfway"], "2023", "Singles"));
    page_scene(s, "artist", "Solo piano", rows);
    s.ytm.front = Some(Front {
        title: "Solo piano".into(),
        ..Default::default()
    });
}

/// A song that nobody has written the words of.
pub fn alike_scene(s: &mut Deck) {
    scene(s);
    let m = &mut s.ytm;
    m.expanded = true;
    m.lyrics = Some(String::new());
    let names = [
        "First light",
        "Slow river",
        "Paper boats",
        "Northbound",
        "Halfway",
        "Late trains",
    ];
    m.alike = alike::Alike {
        to: "0".into(),
        token: 1,
        rows: Some(songs(20, &names, "Solo piano", "")),
    };
    m.queue_alike(1)
}

pub fn undo_scene(s: &mut Deck) {
    timed_scene(s);
    s.ytm.drop_queued(2, "2")
}

pub fn calm_scene(s: &mut Deck) {
    timed_scene(s);
    s.ytm.calm.on = true
}

pub fn expanded_scene(s: &mut Deck) {
    scene(s);
    s.ytm.expanded = true;
    s.ytm.up_next = true;
}

pub fn scene(s: &mut Deck) {
    let m = &mut s.ytm;
    m.open = true;
    m.heading = "Songs".into();
    m.query = rune::TextEdit::new("Piano");
    m.rows = [
        "Clair de lune",
        "Gymnopédie No. 1",
        "Nocturne in E-flat major",
        "Arabesque No. 1",
        "Rêverie",
        "Piano Sonata No. 14",
    ]
    .iter()
    .enumerate()
    .map(|(i, title)| Item {
        id: i.to_string(),
        rank: i,
        explicit: false,
        rating_id: String::new(),
        song: String::new(),
        main_artist: String::new(),
        title: title.to_string(),
        artist: "Solo piano".into(),
        album: false,
        artist_page: false,
        album_title: Default::default(),
        album_id: None,
        artist_id: None,
        section: String::new(),
        art: String::new(),
        len: 220,
        list: false,
    })
    .collect();
    m.queue = m.rows.clone();
    m.position = 47;
    m.playback = Playback::Playing;
}
