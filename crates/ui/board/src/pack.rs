//! Profiles and screens into a file.
pub use backup::{File, Note, Screen, What};

use super::*;
use serde_json::{Value, json};
use std::{io::Write, path::Path};

/// What the file holds, or what stands in the way.
pub fn pack(s: &Deck, what: &What) -> Result<Value, Note> {
    if s.profiles.read_only {
        return Err(Note::NoList);
    }
    let book = &s.profiles.book;
    let part = |id: u64, pages: Option<&[usize]>| {
        let (i, p) = book
            .profiles
            .iter()
            .enumerate()
            .find(|(_, p)| p.id == id)
            .ok_or(Note::NoList)?;
        let content = if id == s.profile {
            backup::archive(s, pages)
        } else if backup::intact(id) {
            backup::archive(&deck::glance(id), pages)
        } else {
            return Err(Note::Damaged(p.name.clone()));
        };
        let key = if pages.is_some() { (0, 0) } else { p.key };
        let used = i == s.profiles.current;
        Ok(json!({"name":p.name,"key":key,"used":used,"content":content}))
    };
    let parts: Vec<Value> = match what {
        What::Everything => book
            .profiles
            .iter()
            .map(|p| part(p.id, None))
            .collect::<Result<_, _>>()?,
        What::Profile => vec![part(s.profile, None)?],
        What::Screens(chosen) => book
            .profiles
            .iter()
            .filter_map(|p| {
                let pages: Vec<_> = chosen.iter().filter(|c| c.0 == p.id).map(|c| c.1).collect();
                (!pages.is_empty()).then(|| part(p.id, Some(&pages)))
            })
            .collect::<Result<_, _>>()?,
    };
    let mut file = json!({
        "format": backup::FORMAT,
        "number": backup::NUMBER,
        "version": env!("CARGO_PKG_VERSION"),
        "saved": chrono::Utc::now().timestamp(),
        "everything": *what == What::Everything,
        "profiles": parts,
    });
    if *what == What::Everything {
        file["rules"] = json!(book.rules);
        file["order"] = json!(book.order);
        file["delay"] = json!(book.delay);
        file["auto_key"] = json!(book.auto_key);
        file["manual"] = json!(book.manual);
        file["shortcuts"] = s.setup.data();
        file["scenes"] = json!(s.scenes.scenes);
        file["strip"] = json!(s.strip);
    }
    Ok(file)
}

/// A name for the file, from what is inside.
pub fn file_name(s: &Deck, what: &What) -> String {
    let name = match what {
        What::Everything => return "margo-backup.json".into(),
        What::Profile => s.profiles.book.profiles[s.profiles.current].name.clone(),
        What::Screens(chosen) => match *chosen.as_slice() {
            [(id, page)] if id == s.profile => display_name(s, page),
            [(id, page)] => {
                let known = s.backup.known.iter().find(|k| k.id == id);
                let deck = known.and_then(|k| k.deck.as_ref());
                deck.map(|d| display_name(d, page)).unwrap_or_default()
            }
            _ => String::new(),
        },
    };
    let safe: String = name
        .chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c })
        .collect();
    match safe.trim_matches(['.', ' ']) {
        "" => "margo-screens.json".into(),
        name => format!("{name}.json"),
    }
}

/// Writes beside the file first, so that a full disk does not cost an older backup.
pub fn write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".tmp");
    let beside = path.with_file_name(name);
    let result = fs::File::create(&beside)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&beside, path));
    if result.is_err() {
        let _ = fs::remove_file(beside);
    }
    result
}

/// Shows what went wrong on the page Backup.
fn tell(s: &mut Deck, note: Note) {
    prefs::close(s);
    s.panel = BACKUP;
    s.backup.note = Some(note)
}

/// Asks where to, and writes the file.
pub fn save(s: &mut Deck, tx: &mut Tx, what: What) {
    if s.access.viewer {
        return;
    }
    s.backup.note = None;
    let bytes = match pack(s, &what) {
        Ok(file) => file.to_string().into_bytes(),
        Err(note) => return tell(s, note),
    };
    let mut options = backup::options(t!("backup-save"));
    options.file_name = Some(file_name(s, &what));
    tx.save_file(options, move |s: &mut Deck, answer, _| match answer {
        Ok(Some(path)) => saved(s, &path, &bytes, what),
        Err(_) => s.status = t!("backup-no-dialog").into(),
        Ok(None) => {}
    })
}

/// Writes the file somebody chose a place for.
pub fn saved(s: &mut Deck, path: &Path, bytes: &[u8], what: What) {
    if write(path, bytes).is_ok() {
        access::audit(s, "export", "backup");
        s.status = notices::done(t!("backup-saved"))
    } else {
        tell(s, Note::NotSaved(what))
    }
}
