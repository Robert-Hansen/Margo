//! The file that holds profiles, screens, rules and settings, and what can be wrong with it.
use super::*;
use profiles::{Book, Key, Order, Profile, Rule};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

/// What files are called inside, and the number of their form.
pub const FORMAT: &str = "Margo 2";
pub const NUMBER: u64 = 2;
/// Files from before there was a number. The content of a profile still has this form.
pub const OLD: &str = "Edge Deck 1";
pub const LARGEST: u64 = 16 * 1024 * 1024;

/// The screens and the look of one profile.
#[derive(Clone)]
pub struct Backup {
    pub layouts: layout::Layouts,
    pub names: Vec<usize>,
    pub titles: Vec<String>,
    pub looks: Vec<String>,
    pub theme: usize,
    pub custom: Option<[u8; 3]>,
    pub font: String,
    pub chart_settings: charts::motion::Settings,
    pub options: options::Options,
    /// Only some screens to share, without paths and links.
    pub shared: bool,
    pub background: Option<PathBuf>,
    pub media: Value,
    pub configs: Value,
    /// Widgets whose content was left out to share them.
    pub left: Vec<u64>,
}

pub struct Part {
    pub name: String,
    pub key: Key,
    pub used: bool,
    pub content: Backup,
}

pub struct File {
    pub version: String,
    /// Seconds since 1970, or 0 when the file does not say.
    pub saved: i64,
    pub everything: bool,
    /// From before a file could hold several profiles.
    pub old: bool,
    pub profiles: Vec<Part>,
    pub rules: Vec<Rule>,
    pub order: Order,
    pub delay: usize,
    pub auto_key: Key,
    pub manual: Option<usize>,
    pub shortcuts: Value,
    pub scenes: Value,
    pub strip: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wrong {
    Unreadable,
    TooLarge,
    NotMargo,
    Damaged,
    /// The version of Margo that saved it.
    Newer(String),
}

impl File {
    /// Whether whole profiles are inside, and not only screens to share.
    pub fn whole(&self) -> bool {
        self.profiles.iter().all(|p| !p.content.shared)
    }

    pub fn screens(&self) -> usize {
        self.profiles.iter().map(|p| p.content.layouts.len()).sum()
    }
}

pub fn open(path: &Path) -> Result<File, Wrong> {
    let size = fs::metadata(path).map_err(|_| Wrong::Unreadable)?.len();
    if size > LARGEST {
        return Err(Wrong::TooLarge);
    }
    read(&fs::read(path).map_err(|_| Wrong::Unreadable)?)
}

/// Checks the whole file. One bad profile makes all of it bad.
pub fn read(bytes: &[u8]) -> Result<File, Wrong> {
    if bytes.len() as u64 > LARGEST {
        return Err(Wrong::TooLarge);
    }
    let mut data: Value = serde_json::from_slice(bytes).map_err(|_| Wrong::NotMargo)?;
    if data["format"] == OLD {
        let name = data["profile"]
            .as_str()
            .filter(|n| named(n))
            .unwrap_or_default();
        let part = Part {
            name: name.into(),
            key: (0, 0),
            used: true,
            content: parse(data).ok_or(Wrong::Damaged)?,
        };
        return Ok(File {
            version: String::new(),
            saved: 0,
            everything: !part.content.shared,
            old: true,
            profiles: vec![part],
            rules: vec![],
            order: Order::default(),
            delay: Book::default().delay,
            auto_key: (0, 0),
            manual: None,
            shortcuts: Value::Null,
            scenes: Value::Null,
            strip: Value::Null,
        });
    }
    if data["format"] != FORMAT {
        return Err(Wrong::NotMargo);
    }
    let number = data["number"].as_u64().ok_or(Wrong::Damaged)?;
    if number > NUMBER {
        let version = data["version"].as_str().unwrap_or_default();
        return Err(Wrong::Newer(version.into()));
    }
    whole(&mut data).ok_or(Wrong::Damaged)
}

fn named(name: &str) -> bool {
    screens::valid(name) && !name.trim().is_empty()
}

fn key(v: &mut Value) -> Option<Key> {
    let key: Key = serde_json::from_value(v.take()).ok()?;
    Some(if setup::fits(key) { key } else { (0, 0) })
}

fn whole(data: &mut Value) -> Option<File> {
    let mut profiles = Vec::new();
    for v in data["profiles"].as_array_mut()? {
        profiles.push(Part {
            name: v["name"].as_str().filter(|n| named(n))?.into(),
            key: key(&mut v["key"])?,
            used: v["used"].as_bool()?,
            content: parse(v["content"].take())?,
        })
    }
    let some = |v: &mut Value| (!v.is_null()).then(|| v.take());
    let book = Book {
        profiles: profiles
            .iter()
            .enumerate()
            .map(|(i, p)| Profile {
                id: i as u64,
                name: p.name.clone(),
                key: p.key,
            })
            .collect(),
        rules: match some(&mut data["rules"]) {
            Some(rules) => serde_json::from_value(rules).ok()?,
            None => vec![],
        },
        order: match some(&mut data["order"]) {
            Some(order) => serde_json::from_value(order).ok()?,
            None => Order::default(),
        },
        delay: match some(&mut data["delay"]) {
            Some(delay) => serde_json::from_value(delay).ok()?,
            None => Book::default().delay,
        },
        manual: serde_json::from_value(data["manual"].take()).ok()?,
        auto_key: match some(&mut data["auto_key"]) {
            Some(mut v) => key(&mut v)?,
            None => (0, 0),
        },
    };
    if !book.valid() {
        return None;
    }
    Some(File {
        version: data["version"].as_str()?.into(),
        saved: data["saved"].as_i64()?,
        everything: data["everything"].as_bool()?,
        old: false,
        profiles,
        rules: book.rules,
        order: book.order,
        delay: book.delay,
        auto_key: book.auto_key,
        manual: book.manual,
        shortcuts: data["shortcuts"].take(),
        scenes: data["scenes"].take(),
        strip: data["strip"].take(),
    })
}

/// The content of one profile.
pub fn parse(mut data: Value) -> Option<Backup> {
    if data["format"] != OLD {
        return None;
    }
    let shared = data["screen"].as_bool()?;
    let grid: Vec<u8> = serde_json::from_value(data["layout"].take()).ok()?;
    let layouts = layout::decode(&grid)?;
    let names: Vec<usize> = serde_json::from_value(data["names"].take()).ok()?;
    if layouts.is_empty() || names.len() != layouts.len() || names.iter().any(|&v| v > 1_000_000) {
        return None;
    }
    let theme = data["accent"].as_u64()? as usize;
    let options: [u8; 16] = serde_json::from_value(data["options"].take()).ok()?;
    if theme >= HUES.len() || !options::Options::valid(&options) {
        return None;
    }
    let titles: Vec<String> = if data["titles"].is_null() {
        vec![String::new(); layouts.len()]
    } else {
        serde_json::from_value(data["titles"].take()).ok()?
    };
    if titles.len() != layouts.len() || !titles.iter().all(|t| screens::valid(t)) {
        return None;
    }
    Some(Backup {
        titles,
        looks: serde_json::from_value(data["themes"].take()).unwrap_or_default(),
        layouts,
        names,
        theme,
        chart_settings: serde_json::from_value(data["chart_settings"].take()).unwrap_or_else(
            |_| charts::motion::Settings {
                speed: serde_json::from_value(data["chart_speed"].take()).unwrap_or_default(),
                ..Default::default()
            },
        ),
        custom: serde_json::from_value(data["custom_accent"].take()).unwrap_or_default(),
        font: studio::resolve(data["widget_font"].as_str().unwrap_or_default()),
        options: options.into(),
        shared,
        background: serde_json::from_value(data["background"].take()).ok(),
        configs: data["configs"].take(),
        left: serde_json::from_value(data["left"].take()).unwrap_or_default(),
        media: data["media"].take(),
    })
}

/// A screen: the id of its profile, and its place there.
pub type Screen = (u64, usize);

/// What goes into a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    Everything,
    Screens(Vec<Screen>),
    /// The profile in use.
    Profile,
}

/// What the page says about the last thing that happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    NotSaved(What),
    /// The profile with this name is damaged, so nothing was saved.
    Damaged(String),
    /// The list of profiles is damaged.
    NoList,
    CopyFailed,
    NotReplaced,
    /// An update comes first.
    Busy,
    NotAdded,
    NotUndone,
    Added(String),
    Replaced,
    Restored,
}

/// A profile that is not in use. Without a deck it cannot be read.
pub struct Known {
    pub id: u64,
    pub deck: Option<Box<Deck>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Profiles,
    Screens,
    Replace,
}

/// A file that somebody looks into.
pub struct Opened {
    pub name: String,
    pub file: Result<File, Wrong>,
    pub way: Way,
    /// The chosen profiles.
    pub parts: BTreeSet<usize>,
    /// The chosen screens: a profile in the file and a place there.
    pub screens: BTreeSet<(usize, usize)>,
    /// For the pictures.
    pub decks: Vec<Deck>,
    /// For each screen: pictures and videos that are not on this computer, buttons to set up
    /// again, and widgets whose content is not in the file.
    pub lost: BTreeMap<(usize, usize), [usize; 3]>,
}

/// How a profile was before screens came in.
pub struct Before {
    pub profile: u64,
    pub layouts: layout::Layouts,
    pub names: Vec<usize>,
    pub titles: Vec<String>,
    pub looks: themes::Looks,
    pub page: usize,
    pub files: Vec<(String, Option<Vec<u8>>)>,
}

pub enum Undo {
    /// The new profiles, and the list from before.
    Profiles(Vec<u64>, Book),
    Screens(Box<Before>),
    /// The name of an automatic copy.
    Copy(String),
}

/// What the page Backup knows.
#[derive(Default)]
pub struct Form {
    /// Only some screens, and not everything.
    pub some: bool,
    pub chosen: BTreeSet<Screen>,
    /// The other profiles, read when the page opens.
    pub known: Vec<Known>,
    /// What `known` was read for.
    pub seen: Option<(u64, Vec<u64>)>,
    pub note: Option<Note>,
    pub open: Option<Opened>,
    /// With the state of the app it belongs to.
    pub undo: Option<(Undo, u64)>,
}

/// The files of a profile. Videos have `playback-<id>.json` as well.
pub const FILES: [&str; 9] = [
    "layout.bin",
    "widget-font.txt",
    charts::motion::FILE,
    appearance::FILE,
    "media.json",
    "work-widgets.json",
    "gallery.json",
    "widget-values.json",
    "playback.json",
];

/// Whether every file of a profile can be read. Looking does not put damaged ones aside.
pub fn intact(id: u64) -> bool {
    use std::io::ErrorKind::NotFound;

    !profiles::stored()
        || fs::read(profiles::file(id, FILES[0])).is_ok_and(|b| layout_file_ok(&b))
            && FILES[1..]
                .iter()
                .all(|name| match fs::read(profiles::file(id, name)) {
                    Ok(bytes) => {
                        *name == FILES[1] || serde_json::from_slice::<Value>(&bytes).is_ok()
                    }
                    Err(e) => e.kind() == NotFound,
                })
}

/// The screens of a file, to draw them.
pub fn shown(content: &Backup) -> Deck {
    // No profile has this id, so there is nothing to read.
    let mut s = glance(u64::MAX);
    s.layouts = content.layouts.clone();
    s.names = content.names.clone();
    s.sidebar = screens::Sidebar::new(content.titles.clone());
    s.looks = themes::from_list(&content.looks, &s.names);
    s.theme = content.theme;
    s.custom.rgb = content.custom;
    s.widget_font = content.font.clone();
    s.chart_settings = content.chart_settings;
    s.options = content.options;
    for r in s.layouts.iter().flatten().filter(|r| r.id != 0) {
        if let Ok((source, checked)) =
            serde_json::from_value(content.configs[r.id.to_string()].clone())
        {
            s.work.set(r.id, source, checked)
        }
    }
    charts::panel::restore_layouts(&mut s.layouts, &s.work);
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn content(shared: bool) -> Value {
        let mut grid = Vec::new();
        layout::encode(
            &vec![vec![layout::placed(kinds::CLOCK, 0, 0, 10, 6)]],
            &mut grid,
        );
        json!({
            "format":OLD, "screen":shared, "names":[4], "layout":grid, "accent":2,
            "options":vec![0; 16], "titles":["Morning"],
        })
    }

    fn file(profiles: usize) -> Value {
        let part =
            |i| json!({"name":format!("P{i}"),"key":[3,65],"used":i==1,"content":content(false)});
        json!({
            "format":FORMAT, "number":NUMBER, "version":"0.2.0", "saved":1_700_000_000,
            "everything":true, "profiles":(0..profiles).map(part).collect::<Vec<_>>(),
            "rules":[{"trigger":"Running","pattern":"game.exe","target":1}],
            "delay":2, "auto_key":[0,0], "manual":null,
        })
    }

    fn see(v: &Value) -> Result<File, Wrong> {
        read(v.to_string().as_bytes())
    }

    fn wrong(v: &Value) -> Option<Wrong> {
        see(v).err()
    }

    #[test]
    fn a_new_file_opens() {
        let f = see(&file(3)).ok().unwrap();
        assert_eq!((f.profiles.len(), f.screens(), f.delay), (3, 3, 2));
        assert!(f.everything && !f.old && f.whole() && f.profiles[1].used);
        assert_eq!((f.version.as_str(), f.saved), ("0.2.0", 1_700_000_000));
        assert_eq!(
            (f.profiles[2].name.as_str(), f.profiles[2].key),
            ("P2", (3, 65))
        );
        assert_eq!(f.rules[0].target, 1);
    }

    #[test]
    fn old_files_open() {
        let mut profile = content(false);
        profile["profile"] = json!("Work");
        for (data, everything, name) in [
            (content(false), true, ""),
            (profile, true, "Work"),
            (content(true), false, ""),
        ] {
            let f = see(&data).ok().unwrap();
            assert!(f.old && f.profiles.len() == 1);
            assert_eq!(f.everything, everything);
            assert_eq!(f.profiles[0].name, name);
            assert_eq!(f.whole(), everything);
        }
    }

    #[test]
    fn says_what_is_wrong() {
        for text in [b"{".as_slice(), b"\x89PNG\r\n", b"{}", b"[1]"] {
            assert_eq!(read(text).err(), Some(Wrong::NotMargo));
        }
        let mut bad = file(3);
        bad["profiles"][1]["content"]["layout"] = json!([1, 2, 3]);
        assert_eq!(wrong(&bad), Some(Wrong::Damaged));
        let mut old = content(false);
        old["names"] = json!([]);
        assert_eq!(wrong(&old), Some(Wrong::Damaged));
        // What a newer file holds is not for this version to judge.
        let newer = json!({"format":FORMAT,"number":3,"version":"0.9.0"});
        assert_eq!(wrong(&newer), Some(Wrong::Newer("0.9.0".into())));
        let path = std::env::temp_dir().join(format!("margo-large-{}", std::process::id()));
        assert_eq!(open(&path).err(), Some(Wrong::Unreadable));
        fs::File::create(&path)
            .unwrap()
            .set_len(LARGEST + 1)
            .unwrap();
        assert_eq!(open(&path).err(), Some(Wrong::TooLarge));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn names_and_rules_must_fit() {
        let mut bad = file(2);
        bad["rules"][0]["target"] = json!(2);
        assert_eq!(wrong(&bad), Some(Wrong::Damaged));
        for (part, value) in [
            ("name", json!(" ")),
            ("name", json!("x".repeat(33))),
            ("key", json!("a")),
        ] {
            let mut bad = file(2);
            bad["profiles"][0][part] = value;
            assert_eq!(wrong(&bad), Some(Wrong::Damaged), "{part}");
        }
        let mut empty = file(2);
        empty["profiles"] = json!([]);
        assert_eq!(wrong(&empty), Some(Wrong::Damaged));
        // A key that cannot be a shortcut is left out.
        let mut odd = file(2);
        odd["profiles"][0]["key"] = json!([0, 65]);
        assert_eq!(see(&odd).ok().unwrap().profiles[0].key, (0, 0));
    }
}
