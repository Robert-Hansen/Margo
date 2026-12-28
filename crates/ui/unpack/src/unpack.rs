//! A file into new profiles, new screens or settings that wait for a restart, and back again.
use super::*;
use backup::{Backup, Before, FILES, File, Opened, Undo, Way};
use profiles::{Book, Profile, Rule};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Path, PathBuf},
};

/// Where settings wait for the restart, below the settings folder. It is never part of a copy.
pub const PREPARED: &str = "update/incoming";

/// Whether a path is on this computer. One to another computer would sign in there.
fn local(path: &Path) -> bool {
    use std::path::{Component, Prefix};

    let disk = |prefix| matches!(prefix, Prefix::Disk(_) | Prefix::VerbatimDisk(_));
    path.is_absolute()
        && match path.components().next() {
            Some(Component::Prefix(prefix)) => disk(prefix.kind()),
            _ => true,
        }
}

fn here(path: &Path) -> bool {
    local(path) && path.is_file()
}

fn paths(record: &Value) -> Vec<PathBuf> {
    serde_json::from_value(record[1].clone()).unwrap_or_default()
}

fn record(content: &Backup, id: u64) -> Option<&Value> {
    let all = content.media.as_array()?;
    all.iter().find(|r| r[0].as_u64() == Some(id))
}

/// Gives every widget a number of its own, and its settings with it, so that nothing is shared
/// with where it came from.
fn settle(s: &mut Deck, content: &Backup, layouts: &mut layout::Layouts, play: bool) {
    for item in layouts.iter_mut().flatten() {
        let old = item.id;
        if folder::holds(item.kind) {
            item.id = layout::fresh_id();
            if let Some(raw) = content.configs[old.to_string()][0].as_str() {
                s.work.set(item.id, folder::portable(raw), 0)
            }
        } else if kinds::has_settings(item.kind) && item.kind != kinds::MACRO {
            if old != 0 {
                item.id = layout::fresh_id();
                if let Ok((source, checked)) =
                    serde_json::from_value::<(String, u8)>(content.configs[old.to_string()].clone())
                {
                    // A file cannot agree to read the messages or to count the time of programs.
                    // The person here does.
                    let private = matches!(item.kind, kinds::MESSAGES | kinds::DAY);
                    let checked = if private { 0 } else { checked };
                    let source = if item.kind == kinds::OWN {
                        let mut kept = own::Kept::read(&source);
                        kept.offer();
                        kept.write()
                    } else {
                        source
                    };
                    s.work.set(item.id, source, checked)
                } else if work::fetches(item.kind) {
                    // The first look at the web would do it otherwise, and end Undo.
                    s.work.set(item.id, work::spec(item.kind).2.into(), 0)
                }
            }
        } else if kinds::is_own(item.kind) {
            item.id = layout::fresh_id();
            let Some(record) = record(content, old) else {
                continue;
            };
            let mut files = if content.shared {
                vec![]
            } else {
                paths(record)
            };
            files.retain(|p| here(p));
            if let Some(path) = files.first() {
                playback::remember(path, item.id, s.profile, &record[2])
            }
            s.tools.place(item.id, item.kind, files, play)
        }
    }
    charts::panel::restore_layouts(layouts, &s.work)
}

/// Puts a whole profile from a file into one that is not in use.
fn fill(s: &mut Deck, content: &Backup) -> io::Result<()> {
    s.theme = content.theme;
    s.custom.rgb = content.custom;
    let kept = s.custom.persist(s.profile);
    s.widget_font = content.font.clone();
    s.status.clear();
    content.chart_settings.apply(s);
    studio::persist(s);
    if !kept || !s.status.is_empty() {
        return Err(io::Error::other("the look was not saved"));
    }
    s.options = content.options;
    s.tools.media.clear();
    if let Some(path) = content.background.as_ref().filter(|p| here(p)) {
        s.tools
            .place(extras::WALLPAPER, 21, vec![path.clone()], false)
    }
    let mut layouts = content.layouts.clone();
    settle(s, content, &mut layouts, false);
    s.names.clear();
    for &name in &content.names {
        s.names.push(if s.names.contains(&name) {
            next_name(&s.names)
        } else {
            name
        })
    }
    s.looks = themes::from_list(&content.looks, &s.names);
    s.sidebar.renew(content.titles.clone());
    s.layouts = layouts;
    layout::follow(s);
    save(s);
    if s.status.is_empty() {
        Ok(())
    } else {
        Err(io::Error::other("the screens were not saved"))
    }
}

fn next_name(names: &[usize]) -> usize {
    names.iter().copied().max().unwrap_or(2).max(2) + 1
}

/// A name that no other profile has: Work, Work 2, Work 3.
pub fn free_name(book: &Book, name: &str) -> String {
    let name = name.trim();
    let name = if name.is_empty() {
        t!("profiles-imported")
    } else {
        name
    };
    let taken = |name: &str| {
        let name = name.to_lowercase();
        book.profiles.iter().any(|p| p.name.to_lowercase() == name)
    };
    if !taken(name) {
        return name.into();
    }
    // One more than there are profiles, so one of them is free.
    (2..book.profiles.len() + 3)
        .map(|n| {
            let end = format!(" {n}");
            let room = screens::MAX_NAME - end.len();
            let start: String = name.chars().take(room).collect();
            start.trim_end().to_owned() + &end
        })
        .find(|name| !taken(name))
        .unwrap_or_default()
}

/// Rules whose profile comes along, pointing to its new place.
fn moved(rules: &[Rule], places: &BTreeMap<usize, usize>) -> Vec<Rule> {
    rules
        .iter()
        .filter_map(|r| {
            let target = *places.get(&r.target)?;
            Some(Rule {
                target,
                ..r.clone()
            })
        })
        .collect()
}

fn refused(s: &Deck) -> io::Result<()> {
    if s.access.viewer || s.profiles.read_only || profiles::held() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

fn made(id: u64, content: &Backup) -> io::Result<()> {
    if !profiles::stored() {
        return Ok(());
    }
    fs::create_dir_all(profiles::file(0, "profiles"))?;
    fs::create_dir(profiles::file(id, ""))?;
    fill(&mut deck::glance(id), content)?;
    if profiles::available(id) {
        Ok(())
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

fn unmake(ids: &[u64]) -> io::Result<()> {
    let mut result = Ok(());
    for &id in ids.iter().filter(|&&id| id != 0 && profiles::stored()) {
        let gone = fs::remove_dir_all(profiles::file(id, ""));
        if gone
            .as_ref()
            .is_err_and(|e| e.kind() != io::ErrorKind::NotFound)
        {
            result = gone
        }
    }
    result
}

/// Makes new profiles from those chosen in a file, with their rules below the ones here.
pub fn add_profiles(s: &mut Deck, file: &File, parts: &BTreeSet<usize>) -> io::Result<()> {
    refused(s)?;
    let before = s.profiles.book.clone();
    let mut book = before.clone();
    let mut places = BTreeMap::new();
    let mut ids = Vec::new();
    for &i in parts {
        let part = &file.profiles[i];
        let id = layout::fresh_id();
        ids.push(id);
        if let Err(e) = made(id, &part.content) {
            let _ = unmake(&ids);
            return Err(e);
        }
        let taken = part.key == book.auto_key
            || s.setup.keys.contains(&part.key)
            || book.profiles.iter().any(|p| p.key == part.key);
        places.insert(i, book.profiles.len());
        book.profiles.push(Profile {
            id,
            name: free_name(&book, &part.name),
            key: if taken { (0, 0) } else { part.key },
        })
    }
    book.rules.extend(moved(&file.rules, &places));
    if !profiles::commit(s, book) {
        let _ = unmake(&ids);
        s.status.clear();
        return Err(io::Error::other("the list was not saved"));
    }
    setup::refresh_keys(s);
    access::audit(s, "import", "profiles");
    remember(s, Undo::Profiles(ids, before));
    Ok(())
}

/// The files that change when screens come in, and one for each video.
fn files(new: &[u64]) -> Vec<String> {
    let mut all: Vec<_> = ["layout.bin", "media.json", "work-widgets.json"]
        .map(String::from)
        .into();
    all.extend(new.iter().map(|id| format!("playback-{id}.json")));
    all
}

fn widgets(s: &Deck) -> BTreeSet<u64> {
    s.layouts.iter().flatten().map(|r| r.id).collect()
}

/// Puts the chosen screens behind those of the profile in use.
pub fn add_screens(
    s: &mut Deck,
    file: &File,
    screens: &BTreeSet<(usize, usize)>,
) -> io::Result<()> {
    refused(s)?;
    // What is on screen now is what Undo goes back to.
    save(s);
    if !s.status.is_empty() {
        s.status.clear();
        return Err(io::Error::other("the screens were not saved"));
    }
    let mut before = Before {
        profile: s.profile,
        layouts: s.layouts.clone(),
        names: s.names.clone(),
        titles: s.sidebar.titles.clone(),
        looks: s.looks.clone(),
        page: s.page,
        files: files(&[])
            .into_iter()
            .map(|name| {
                let bytes = fs::read(profiles::file(s.profile, &name)).ok();
                (name, bytes.filter(|_| profiles::stored()))
            })
            .collect(),
    };
    let old = widgets(s);
    for (i, part) in file.profiles.iter().enumerate() {
        let content = &part.content;
        let pages = screens.iter().filter(|c| c.0 == i).map(|c| c.1);
        let pages: Vec<usize> = pages.collect();
        let mut layouts = pages.iter().map(|&p| content.layouts[p].clone()).collect();
        settle(s, content, &mut layouts, true);
        for (p, layout) in pages.into_iter().zip(layouts) {
            let name = next_name(&s.names);
            let look = content.looks.get(p..=p).unwrap_or_default();
            s.looks.extend(themes::from_list(look, &[name]));
            s.names.push(name);
            s.sidebar.titles.push(if content.titles[p].is_empty() {
                screen_name(content.names[p])
            } else {
                content.titles[p].clone()
            });
            s.layouts.push(layout)
        }
    }
    s.swipe = Swipe::new(s.layouts.len());
    layout::follow(s);
    save(s);
    let new: Vec<_> = widgets(s).difference(&old).copied().collect();
    let videos = files(&new).into_iter().skip(before.files.len());
    before.files.extend(videos.map(|name| (name, None)));
    if !s.status.is_empty() {
        let _ = take_back(s, &before);
        s.status.clear();
        return Err(io::Error::other("the screens were not saved"));
    }
    access::audit(s, "import", "screens");
    remember(s, Undo::Screens(Box::new(before)));
    Ok(())
}

fn take_back(s: &mut Deck, before: &Before) -> io::Result<()> {
    let new = widgets(s);
    s.layouts = before.layouts.clone();
    layout::follow(s);
    for id in new.difference(&widgets(s)) {
        s.work.remove(*id);
        s.tools.media.remove(id);
    }
    s.names = before.names.clone();
    s.looks = before.looks.clone();
    s.sidebar.titles = before.titles.clone();
    s.swipe = Swipe::new(s.layouts.len());
    let panel = s.panel;
    select_page(s, before.page);
    s.panel = panel;
    startup::refresh_menu(s);
    if s.active {
        sync(s)
    }
    if !profiles::stored() {
        return Ok(());
    }
    // The same bytes as before, and not only the same settings.
    for (name, bytes) in &before.files {
        if let Some(bytes) = bytes {
            profiles::write(before.profile, name, bytes)?
        } else if let Err(e) = fs::remove_file(profiles::file(before.profile, name))
            && e.kind() != io::ErrorKind::NotFound
        {
            return Err(e);
        }
    }
    Ok(())
}

/// Tells two states of the app apart, so that Undo never takes back something newer.
pub fn state(s: &Deck) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut hash = std::hash::DefaultHasher::new();
    let configs: BTreeMap<_, _> = widgets(s)
        .into_iter()
        .map(|id| (id, s.work.config(id)))
        .collect();
    let media: BTreeMap<_, _> = s
        .tools
        .media
        .iter()
        .map(|(id, m)| (id, (&m.files, s.tools.cut(*id))))
        .map(|(id, (files, cut))| {
            (
                id,
                json!([files, cut.as_ref().map(playback::settings_data)]),
            )
        })
        .collect();
    let counted: BTreeMap<_, _> = {
        let values = s.sessions.0.lock().unwrap();
        let mine = widgets(s).into_iter();
        mine.filter_map(|id| Some((id, values.get(&id)?)))
            .map(|(id, v)| (id, (v.scores, v.glasses, v.number)))
            .collect()
    };
    let all = json!([
        [s.profile, s.profiles.book, s.setup.data(), s.scenes.scenes],
        [s.strip, s.theme, s.custom.rgb],
        [s.widget_font, s.chart_settings, s.options, s.names],
        [
            s.sidebar.titles,
            themes::to_list(s),
            configs,
            media,
            counted
        ],
    ]);
    all.to_string().hash(&mut hash);
    format!("{:?}", s.layouts).hash(&mut hash);
    hash.finish()
}

pub fn remember(s: &mut Deck, undo: Undo) {
    s.backup.undo = Some((undo, state(s)))
}

/// Whether nothing has changed since.
pub fn can_undo(s: &Deck) -> bool {
    !s.access.viewer
        && s.backup
            .undo
            .as_ref()
            .is_some_and(|(_, then)| *then == state(s))
}

/// Takes back what was added. A copy to restore needs a restart, so its name is returned.
pub fn undo(s: &mut Deck) -> io::Result<Option<String>> {
    if !can_undo(s) {
        return Ok(None);
    }
    refused(s)?;
    let Some((undo, _)) = s.backup.undo.take() else {
        return Ok(None);
    };
    if let Undo::Copy(name) = &undo {
        let name = name.clone();
        remember(s, undo);
        return Ok(Some(name));
    }
    let done = take(s, &undo);
    if done.is_err() {
        remember(s, undo)
    }
    done.map(|()| None)
}

fn take(s: &mut Deck, undo: &Undo) -> io::Result<()> {
    access::audit(s, "undo import", "backup");
    match undo {
        Undo::Profiles(ids, book) => {
            if ids.contains(&s.profile) {
                // New ones are at the end, so the first is one from before.
                profiles::activate(s, 0)
            }
            if !profiles::commit(s, book.clone()) {
                return Err(io::Error::other("the list was not saved"));
            }
            setup::refresh_keys(s);
            // Without the list nobody sees the files any more.
            let _ = unmake(ids);
            Ok(())
        }
        Undo::Screens(before) => take_back(s, before),
        Undo::Copy(_) => Ok(()),
    }
}

/// Pictures and buttons that will be empty, for each screen. The place after the last screen
/// stands for the picture behind all of them.
fn lost(file: &File) -> BTreeMap<(usize, usize), [usize; 3]> {
    let mut all = BTreeMap::new();
    let away = |paths: Vec<PathBuf>| paths.iter().filter(|p| !here(p)).count();
    for (i, part) in file.profiles.iter().enumerate() {
        let content = &part.content;
        for (p, list) in content.layouts.iter().enumerate() {
            let mut n = [0; 3];
            for r in list {
                n[2] += content.left.contains(&r.id) as usize;
                if let Some(record) = record(content, r.id).filter(|_| kinds::is_picture(r.kind)) {
                    n[0] += away(paths(record))
                }
                if folder::holds(r.kind)
                    && let Some(raw) = content.configs[r.id.to_string()][0].as_str()
                {
                    n[1] += folder::unset(raw)
                }
            }
            all.insert((i, p), n);
        }
        let behind = away(content.background.iter().cloned().collect());
        all.insert((i, content.layouts.len()), [behind, 0, 0]);
    }
    all
}

/// Asks for a file, and shows what is inside on the page Backup.
pub fn choose(s: &mut Deck, tx: &mut Tx) {
    if s.access.viewer {
        return;
    }
    tx.open_file(
        backup::options(t!("backup-open")),
        |s: &mut Deck, answer, _| match answer {
            Ok(Some(path)) => {
                prefs::close(s);
                s.panel = BACKUP;
                open(s, &path)
            }
            Err(_) => s.status = t!("backup-no-dialog").into(),
            Ok(None) => {}
        },
    )
}

/// Looks into a file. Nothing changes yet.
pub fn open(s: &mut Deck, path: &Path) {
    let file = backup::open(path);
    let name = path.file_name().unwrap_or_default();
    s.backup.open = Some(opened(name.to_string_lossy().into_owned(), file));
    s.backup.note = None;
    s.backup.undo = None
}

pub fn opened(name: String, mut file: Result<File, backup::Wrong>) -> Opened {
    for part in file.iter_mut().flat_map(|f| &mut f.profiles) {
        empty_buttons(&mut part.content)
    }
    let mut o = Opened {
        name,
        file,
        way: Way::Profiles,
        parts: BTreeSet::new(),
        screens: BTreeSet::new(),
        decks: vec![],
        lost: BTreeMap::new(),
    };
    if let Ok(file) = &o.file {
        if !file.whole() || file.old {
            o.way = Way::Screens
        }
        o.parts = (0..file.profiles.len()).collect();
        for (i, part) in file.profiles.iter().enumerate() {
            o.screens
                .extend((0..part.content.layouts.len()).map(|p| (i, p)));
            o.decks.push(backup::shown(&part.content))
        }
        o.lost = lost(file)
    }
    o
}

/// Takes the apps, shortcuts and channels away from buttons. Already drawing the symbol of an app
/// would touch the path that a stranger wrote into the file.
fn empty_buttons(content: &mut Backup) {
    let buttons = content.layouts.iter().flatten();
    for r in buttons.filter(|r| folder::holds(r.kind)) {
        if let Some(config) = content.configs.get_mut(r.id.to_string()) {
            let raw = config[0].as_str().map(folder::portable);
            *config = raw.map_or(serde_json::Value::Null, |raw| serde_json::json!([raw, 0]))
        }
    }
}

/// Empties a profile that something else takes the place of.
fn empty(id: u64) -> io::Result<()> {
    let folder = profiles::file(id, "");
    for entry in fs::read_dir(&folder)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if FILES.contains(&&*name) || name.starts_with("playback-") {
            fs::remove_file(entry.path())?
        }
    }
    Ok(())
}

/// Makes the settings that the next start swaps in: those of now, with the profiles, rules and
/// shortcuts of the file. A file with one profile from before only replaces the one in use.
pub fn prepare(s: &mut Deck, file: &File, settings: &Path) -> io::Result<()> {
    refused(s)?;
    save(s);
    if !s.status.is_empty() {
        s.status.clear();
        return Err(io::Error::other("the screens were not saved"));
    }
    let folder = settings.join(PREPARED);
    if folder.exists() {
        fs::remove_dir_all(&folder)?
    }
    let result = margo_upgrade::snapshot(settings, &folder)
        .and_then(|()| profiles::within(&folder, || exchange(s, file)));
    if result.is_err() {
        let _ = fs::remove_dir_all(&folder);
    }
    result
}

fn exchange(s: &Deck, file: &File) -> io::Result<()> {
    let write = |name: &str, data: Value| profiles::write(0, name, data.to_string().as_bytes());
    // The new screens are not shown before somebody turns the overlay on.
    if let Some(mut overlay) = profiles::json::<Map<String, Value>>(0, output::FILE) {
        overlay.insert("enabled".into(), json!(false));
        write(output::FILE, overlay.into())?
    }
    if file.old {
        empty(s.profile)?;
        return fill(&mut deck::glance(s.profile), &file.profiles[0].content);
    }
    empty(0)?;
    let others = profiles::file(0, "profiles");
    if others.exists() {
        fs::remove_dir_all(others)?
    }
    let mut book = Book {
        profiles: vec![],
        rules: file.rules.clone(),
        manual: file.manual,
        delay: file.delay,
        auto_key: file.auto_key,
        order: file.order.clone(),
    };
    for (i, part) in file.profiles.iter().enumerate() {
        let id = if i == 0 { 0 } else { layout::fresh_id() };
        if i == 0 {
            fill(&mut deck::glance(0), &part.content)?
        } else {
            made(id, &part.content)?
        }
        book.profiles.push(Profile {
            id,
            name: free_name(&book, &part.name),
            key: part.key,
        })
    }
    write(profiles::BOOK, json!(book))?;
    // What a file has no good answer for stays as it is here.
    if serde_json::from_value::<([(u32, u32); 3], bool)>(file.shortcuts.clone())
        .is_ok_and(|(keys, _)| keys.into_iter().all(setup::fits))
    {
        write("shortcuts.json", file.shortcuts.clone())?
    }
    if let Some(scenes) = scenes::received(file.scenes.clone()) {
        write(scenes::FILE, json!(scenes))?
    }
    if file.strip.is_object() && serde_json::from_value::<strip::Strip>(file.strip.clone()).is_ok()
    {
        write(strip::FILE, file.strip.clone())?
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_is_asked_for_files() {
        for path in [
            r"\\server\share\a.png",
            "//server/share/a.png",
            r"\/server\share\a.png",
            r"\\?\UNC\server\share\a.png",
            r"\\.\pipe\a",
            "a.png",
        ] {
            assert!(cfg!(not(windows)) || !local(Path::new(path)), "{path}");
        }
        assert!(local(&std::env::temp_dir().join("a.png")));
    }

    #[test]
    fn a_file_cannot_turn_on_what_is_private() {
        let mut s = glance(u64::MAX);
        let items = [(kinds::MESSAGES, 0), (kinds::DAY, 24)].map(|(kind, x)| {
            let mut item = layout::placed(kind, x, 0, 24, 12);
            item.id = layout::fresh_id();
            s.work.set(item.id, String::new(), 1);
            item
        });
        s.layouts = vec![items.to_vec()];
        s.names = vec![0];
        let file = backup::archive(&s, None).to_string();
        let content = &backup::read(file.as_bytes()).ok().unwrap().profiles[0].content;
        for item in items {
            assert_eq!(content.configs[item.id.to_string()][1], 1)
        }
        let mut layouts = content.layouts.clone();
        settle(&mut s, content, &mut layouts, false);
        for item in &layouts[0] {
            assert_eq!(s.work.config(item.id).unwrap().1, 0)
        }
    }

    #[test]
    fn a_file_cannot_ask_an_address() {
        let mut s = glance(u64::MAX);
        let mut item = layout::placed(kinds::OWN, 0, 0, 24, 12);
        item.id = layout::fresh_id();
        s.layouts = vec![vec![item]];
        s.names = vec![0];
        let made = own::Kept {
            address: "http://192.168.1.1/restart?token=a&key=b".into(),
            ..own::Kept::default()
        };
        s.work.set(item.id, made.write(), 0);
        let file = |pages: Option<&[usize]>| backup::archive(&s, pages).to_string();
        // Screens for others have no keys. A copy for the person here has all of it.
        assert!(!file(Some(&[0])).contains("key=b") && file(None).contains("key=b"));
        let content = &backup::read(file(None).as_bytes()).ok().unwrap().profiles[0].content;
        let mut layouts = content.layouts.clone();
        settle(&mut s, content, &mut layouts, false);
        let kept = own::read(&s, layouts[0][0].id);
        assert_eq!((kept.address, kept.offered), (String::new(), made.address));
    }
}
