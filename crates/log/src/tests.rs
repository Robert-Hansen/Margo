use super::*;
use chrono::TimeDelta;
use std::{
    io::Write,
    ops::Deref,
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
};

/// A folder that goes away with its test: these tests write megabytes.
struct Temporary(PathBuf);

impl Deref for Temporary {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Temporary {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new empty folder.
fn temporary() -> Temporary {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("margo-log-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    Temporary(folder)
}

fn size(file: &Path) -> u64 {
    std::fs::metadata(file).unwrap().len()
}

/// Adds bytes as they are, as a crash could leave them.
fn append_bytes(folder: &Path, bytes: &[u8]) {
    let file = folder.join("margo.log");
    let mut file = std::fs::OpenOptions::new().append(true).open(file).unwrap();
    file.write_all(bytes).unwrap();
}

#[test]
fn private_things_are_taken_out() {
    for (text, clean_text) in [
        (
            r"Cannot open C:\Users\Anna\Music\My song.mp3",
            "Cannot open <file>",
        ),
        ("Cannot open /home/anna/My song.mp3", "Cannot open <file>"),
        (
            "GET https://cal.example/private-9f3/basic.ics failed",
            "GET <link> failed",
        ),
        ("Signed in as someone@example.com", "Signed in as <account>"),
        ("token=abc123 refused", "token=<hidden> refused"),
        ("No answer from 192.168.1.20", "No answer from <address>"),
    ] {
        assert_eq!(clean(text), clean_text);
    }
    assert_eq!(
        clean("Drawing took 40 ms at 2560 × 720"),
        "Drawing took 40 ms at 2560 × 720"
    );
}

#[test]
fn private_things_in_other_shapes_are_taken_out_too() {
    for (text, clean_text) in [
        // Names have apostrophes, which do not end a path.
        (r"Cannot open D:\Music\Don't Stop.mp3", "Cannot open <file>"),
        (
            "Cannot open '/home/o'brien/a song.mp3' now",
            "Cannot open '<file>' now",
        ),
        (
            r#"open "C:\\Users\\Anna\\a b.json" failed"#,
            r#"open "<file>" failed"#,
        ),
        (r"Lost \\server\share\My song.mp3", "Lost <file>"),
        ("Read ~/Music/My song.mp3", "Read <file>"),
        ("Read /My Music/song.mp3", "Read <file>"),
        (
            "for url (http://10.0.0.2:4455/x?token=a)",
            "for url (<link>)",
        ),
        (
            r#"{"access_token":"ab.c-1"}"#,
            r#"{"access_token":"<hidden>"}"#,
        ),
        (
            "Authorization: Bearer abcdef123456",
            "Authorization: <hidden>",
        ),
        ("Sent Bearer abcdef123456", "Sent Bearer <hidden>"),
        ("Cookie: SID=a1; HSID=b2", "Cookie: <hidden>"),
        (
            "Ping fe80::1c2b:3 and 2001:db8:0:0:0:0:0:1",
            "Ping <address> and <address>",
        ),
    ] {
        assert_eq!(clean(text), clean_text, "{text}");
    }
    for text in [
        "At 14:03:22 in std::fs, 5 km/h and/or 3 / 4",
        "exit code: 5, driver 32.0.101.6078",
    ] {
        assert_eq!(clean(text), text);
    }
}

#[test]
fn names_of_the_person_and_the_computer_are_taken_out() {
    let names = clean::names(&["Anna", "DESK-PC", "al"].map(String::from)).unwrap();
    assert_eq!(
        names.replace_all("anna on desk-pc, al, Annabel", "<name>"),
        "<name> on <name>, al, Annabel"
    );
    assert!(clean::names(&["al".to_owned()]).is_none());
}

#[test]
fn the_same_line_again_only_counts() {
    let mut book = Book::default();
    for _ in 0..100_000 {
        book.add(Level::Error, "displays", "Lost the display");
    }
    assert_eq!(book.lines().len(), 1);
    assert_eq!(book.lines()[0].times, 100_000);
}

#[test]
fn a_repeated_line_is_written_once_with_its_count() {
    let folder = temporary();
    let mut book = Book::default();
    book.open(&folder).unwrap();
    for _ in 0..3 {
        book.add(Level::Warning, "music", "Gone");
    }
    book.add(Level::Info, "music", "Back");
    let text = std::fs::read_to_string(folder.join("margo.log")).unwrap();
    assert_eq!(text.matches("Gone").count(), 1);
    assert!(text.contains(" WARN   music  Gone\n(3 times)\n"), "{text}");
    let mut next = Book::default();
    next.open(&folder).unwrap();
    assert_eq!(next.lines()[0].times, 3);
    // The same text after a new start is a new line.
    next.add(Level::Info, "music", "Back");
    assert_eq!(next.lines().len(), 3);
}

#[test]
fn old_lines_make_room() {
    let mut book = Book::default();
    let start = Local::now();
    for i in 0..LINES + 10 {
        // One a second, which is not too much.
        let at = start + TimeDelta::seconds(i as i64);
        book.add_at(at, Level::Info, "app", &format!("Line {i}"));
    }
    assert_eq!(book.lines().len(), LINES);
    assert_eq!(book.lines()[0].text, "Line 10");
}

#[test]
fn what_was_written_is_read_again() {
    let folder = temporary();
    let mut book = Book::default();
    book.open(&folder).unwrap();
    book.add(Level::Error, "app", "Stopped\nat board/src/layout.rs:12");
    // A crash in the middle of a line, and a letter that is no text.
    append_bytes(&folder, b"2026-12-25 14:0\xFF");
    let mut next = Book::default();
    next.open(&folder).unwrap();
    assert_eq!(next.lines()[0].text, "Stopped\nat board/src/layout.rs:12");
    assert_eq!(next.lines()[0].level, Level::Error);
    assert_eq!(next.lines()[0].part, "app");
    // The half line does not swallow the next one.
    next.add(Level::Info, "app", "Again");
    let mut last = Book::default();
    last.open(&folder).unwrap();
    assert_eq!(last.lines().last().unwrap().text, "Again");
}

#[test]
fn lines_from_before_the_file_go_into_it() {
    let folder = temporary();
    let mut book = Book::default();
    book.add(Level::Info, "app", "First");
    book.open(&folder).unwrap();
    let mut next = Book::default();
    next.open(&folder).unwrap();
    assert_eq!(next.lines()[0].text, "First");
}

#[test]
fn the_file_stays_small() {
    let folder = temporary();
    let mut book = Book::default();
    book.open(&folder).unwrap();
    for i in 0..40_000 {
        book.write_line(&format!("A line of a usual length, number {i}"));
    }
    assert!(size(&folder.join("margo.log")) <= FILE_LIMIT);
    assert!(size(&folder.join("margo.old.log")) <= FILE_LIMIT);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
}

#[test]
fn lines_in_turn_are_slowed_down() {
    let mut book = Book::default();
    let now = Local::now();
    for i in 0..10_000 {
        let text = if i % 2 == 0 { "Lost" } else { "Found" };
        book.add_at(now, Level::Error, "displays", text);
    }
    assert_eq!(book.lines().len(), A_MINUTE);
    book.add_at(
        now,
        Level::Error,
        "music",
        "Another part still gets through",
    );
    assert_eq!(book.lines().last().unwrap().part, "music");
    let later = now + TimeDelta::seconds(61);
    book.add_at(later, Level::Info, "displays", "Later");
    let texts: Vec<_> = book.lines().iter().map(|l| l.text.clone()).collect();
    assert!(texts.contains(&format!("{} more lines were left out", 10_000 - A_MINUTE)));
}

#[test]
fn a_clock_that_is_set_back_does_not_silence_a_part() {
    let mut book = Book::default();
    let now = Local::now();
    for i in 0..A_MINUTE {
        book.add_at(now, Level::Info, "app", &format!("Line {i}"));
    }
    book.add_at(now - TimeDelta::hours(1), Level::Info, "app", "Earlier");
    assert_eq!(book.lines().last().unwrap().text, "Earlier");
}

#[test]
fn a_long_line_is_cut() {
    let mut book = Book::default();
    book.add(Level::Error, "app", &"æ".repeat(1_000_000));
    assert!(book.lines()[0].text.chars().count() <= LINE_LIMIT + 1);
}

#[test]
fn a_huge_file_is_made_small() {
    let folder = temporary();
    for name in ["margo.log", "margo.old.log"] {
        std::fs::write(folder.join(name), "An old line\n".repeat(1_000_000)).unwrap();
    }
    Book::default().open(&folder).unwrap();
    for name in ["margo.log", "margo.old.log"] {
        assert!(size(&folder.join(name)) <= FILE_LIMIT, "{name}");
    }
}

#[test]
fn a_file_that_cannot_make_room_stops_growing() {
    let folder = temporary();
    // A folder with something in it cannot be replaced by a file.
    std::fs::create_dir_all(folder.join("margo.old.log/x")).unwrap();
    let mut book = Book::default();
    let _ = book.open(&folder);
    for i in 0..40_000 {
        book.write_line(&format!("A line of a usual length, number {i}"));
    }
    assert!(size(&folder.join("margo.log")) <= FILE_LIMIT);
}

#[test]
fn a_huge_file_that_cannot_be_made_small_is_not_added_to() {
    let folder = temporary();
    let old = folder.join("margo.old.log");
    std::fs::write(&old, "An old line\n".repeat(200_000)).unwrap();
    let mut rights = std::fs::metadata(&old).unwrap().permissions();
    rights.set_readonly(true);
    std::fs::set_permissions(&old, rights).unwrap();
    let mut book = Book::default();
    let opened = book.open(&folder);
    book.add(Level::Info, "app", "Still here");
    // It was removed, or nothing is written beside it.
    assert!(!old.exists() || opened.is_err() && !folder.join("margo.log").exists());
    assert_eq!(book.lines().last().unwrap().text, "Still here");
}

#[test]
fn without_its_folder_it_stays_in_memory() {
    let folder = temporary();
    let file = folder.join("file");
    std::fs::write(&file, "").unwrap();
    let mut book = Book::default();
    assert!(book.open(&file.join("log")).is_err());
    book.add(Level::Info, "app", "Still here");
    assert_eq!(book.lines().len(), 1);
}

#[test]
fn another_file_with_a_limit_keeps_one_old_one() {
    let folder = temporary();
    let file = folder.join("activity.jsonl");
    for i in 0..40_000 {
        let line = format!("{{\"action\":{i},\"some\":\"thing more\"}}");
        append(&file, &line, FILE_LIMIT).unwrap();
    }
    assert!(size(&file) <= FILE_LIMIT);
    assert!(size(&folder.join("activity.old.jsonl")) <= FILE_LIMIT);
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.ends_with("{\"action\":39999,\"some\":\"thing more\"}\n"));
}

#[test]
fn a_file_from_before_the_limit_is_cut_to_it() {
    let folder = temporary();
    let file = folder.join("activity.jsonl");
    std::fs::write(&file, "An old line\n".repeat(1_000)).unwrap();
    append(&file, "A new line of text", 500).unwrap();
    assert!(size(&file) <= 500);
    let old = std::fs::read_to_string(folder.join("activity.old.jsonl")).unwrap();
    assert!(old.len() <= 500 && old.starts_with("An old line\n"));
    // A line that no file could hold is not written.
    assert!(append(&file, &"x".repeat(500), 500).is_err());
    assert!(size(&file) <= 500);
}

#[test]
fn sharing_takes_the_newest_whole_lines() {
    let mut book = Book::default();
    for i in 0..100 {
        book.add(Level::Info, "app", &format!("Line {i} æøå"));
    }
    let (text, count) = share(&book.lines(), 500);
    assert!(text.chars().count() <= 500 && count < 100);
    assert!(text.ends_with("Line 99 æøå\n"));
    assert_eq!(text.lines().count(), count);
}

#[test]
fn a_panic_names_the_place_by_its_last_parts() {
    assert_eq!(
        place(r"C:\a\crates\ui\board\src\layout.rs", 12),
        "board/src/layout.rs:12"
    );
    assert_eq!(place("main.rs", 1), "main.rs:1");
}

#[test]
fn many_threads_and_a_log_call_inside_a_log_call_do_not_stop_it() {
    // What a panic hook does when the log itself panicked.
    with(|_| info("guard", "From inside"));
    std::thread::scope(|scope| {
        for part in PARTS {
            scope.spawn(move || error(part, "From a thread"));
        }
    });
    let lines = lines();
    assert!(lines.iter().all(|l| l.text != "From inside"));
    let threads = lines.iter().filter(|l| l.text == "From a thread");
    assert_eq!(threads.count(), PARTS.len());
    assert!(version() >= PARTS.len() as u64);
    assert!(lines.windows(2).all(|w| w[0].number < w[1].number));
}

#[test]
fn a_panic_is_logged_as_an_error() {
    catch_panics();
    let caught = std::panic::catch_unwind(|| panic!("Broke at {}", "192.168.1.20"));
    assert!(caught.is_err());
    let line = lines()
        .into_iter()
        .find(|l| l.text.starts_with("Broke"))
        .unwrap();
    assert_eq!((line.level, line.part.as_ref()), (Level::Error, "app"));
    let start = "Broke at <address>\nat log/src/tests.rs:";
    assert!(line.text.starts_with(start), "{}", line.text);
}

#[test]
fn links_and_paths_in_odd_places_are_taken_out() {
    for (text, clean_text) in [
        (
            "Cannot open file:///C:/Users/Bob/My secret song.mp3",
            "Cannot open <file>",
        ),
        ("https://x.example/Don't/private failed", "<link> failed"),
        ("Got 'https://x.example/a'", "Got '<link>'"),
        (
            "dns error for cal.example.com/private-9f3/basic.ics",
            "dns error for <link>",
        ),
        ("No 192.168.1.20:8123/api/private", "No <link>"),
        ("Cannot open /My song.mp3", "Cannot open <file>"),
        ("read </home/bob/My song.mp3>", "read <<file>"),
        ("open=>/home/bob/a b.mp3", "open=><file>"),
        ("path:|/home/bob/a b.mp3", "path:|<file>"),
        ("open ‘/home/bob/a.mp3’", "open ‘<file>"),
    ] {
        assert_eq!(clean(text), clean_text, "{text}");
    }
    for text in [
        "5 km/h and/or 3 / 4",
        "Stopped at board/src/layout.rs:12",
        "Use /help",
    ] {
        assert_eq!(clean(text), text);
    }
}

#[test]
fn code_is_not_an_address() {
    for text in ["f64::MAX", "d3d12::Device failed", "f32::add and Vec::new"] {
        assert_eq!(clean(text), text);
    }
    for text in [
        "fe80::1c2b:3%4",
        "fd12:3456::1",
        "2001:db8::",
        "ff02::fb",
        "fe80::abcd",
    ] {
        assert!(clean(text).starts_with("<address>"), "{text}");
    }
}

#[test]
fn a_panic_message_is_cleaned_before_it_is_cut() {
    for private in ["someone@example.com", "192.168.100.200"] {
        for before in LINE_LIMIT - 225..LINE_LIMIT - 195 {
            let text = panic_text(&format!("{} {private}", "x".repeat(before)));
            assert!(!text.contains("some") && !text.contains("192."), "{text}");
        }
    }
    // A huge one is cut roughly first, never inside a word.
    let huge = "someone@example.com ".repeat(100_000);
    let text = panic_text(&huge);
    assert!(text.chars().count() <= LINE_LIMIT - 199);
    assert!(!text.contains("some"), "{text}");
}

fn about_the_file(book: &Book) -> usize {
    let lines = book.lines();
    lines.iter().filter(|l| l.text.contains("its file")).count()
}

#[test]
fn writing_that_fails_for_a_while_goes_on_later() {
    let folder = temporary();
    let inner = folder.join("log");
    let mut book = Book::default();
    book.open(&inner).unwrap();
    std::fs::remove_dir_all(&inner).unwrap();
    for i in 0..5 {
        book.add(Level::Info, "app", &format!("Lost {i}"));
    }
    assert_eq!(about_the_file(&book), 1);
    std::fs::create_dir(&inner).unwrap();
    book.add(Level::Info, "app", "Back again");
    let text = std::fs::read_to_string(inner.join("margo.log")).unwrap();
    assert!(text.contains("Back again"), "{text}");
    // The next time it fails, it says so again.
    std::fs::remove_dir_all(&inner).unwrap();
    book.add(Level::Info, "app", "Gone");
    assert_eq!(about_the_file(&book), 2);
}

#[test]
fn opening_the_same_folder_again_adds_nothing() {
    let folder = temporary();
    let mut book = Book::default();
    book.add(Level::Info, "app", "Early");
    book.open(&folder).unwrap();
    book.add(Level::Error, "guard", "Margo stopped");
    let file = folder.join("margo.log");
    let before = (book.lines(), std::fs::read(&file).unwrap());
    book.open(&folder).unwrap();
    assert_eq!((book.lines(), std::fs::read(&file).unwrap()), before);
    book.add(Level::Info, "app", "Goes on");
    let text = std::fs::read_to_string(&file).unwrap();
    assert_eq!((text.lines().count(), book.lines().len()), (3, 3));
}

#[test]
fn writing_stops_for_good_when_the_limit_cannot_be_kept() {
    let folder = temporary();
    let file = folder.join("margo.log");
    std::fs::create_dir_all(folder.join("margo.old.log/x")).unwrap();
    std::fs::write(&file, "x\n".repeat(FILE_LIMIT as usize / 2)).unwrap();
    let writable = std::fs::metadata(&file).unwrap().permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    std::fs::set_permissions(&file, read_only).unwrap();
    let mut book = Book::default();
    book.open(&folder).unwrap();
    book.add(Level::Info, "app", "One");
    std::fs::set_permissions(&file, writable).unwrap();
    book.add(Level::Info, "app", "Two");
    assert_eq!(about_the_file(&book), 1);
    assert_eq!(size(&file), FILE_LIMIT);
}

/// Two errors in turn, four times a second.
fn keep_failing(book: &mut Book, start: DateTime<Local>, seconds: i64) {
    for i in 0..seconds * 4 {
        let text = if i % 2 == 0 { "Lost" } else { "Found" };
        let at = start + TimeDelta::milliseconds(i * 250);
        book.add_at(at, Level::Error, "displays", text);
    }
}

#[test]
fn a_part_that_keeps_failing_pushes_out_nobody() {
    let mut book = Book::default();
    let start = Local::now();
    book.add_at(start, Level::Error, "music", "The one that matters");
    keep_failing(&mut book, start, 2 * 60 * 60);
    assert_eq!(book.lines()[0].text, "The one that matters");
    // 120 in the first minute, then 10 and the note about the rest.
    assert!(book.lines().len() <= 1 + A_MINUTE + 119 * (SLOWED + 1));
}

#[test]
fn a_part_that_calms_down_may_write_as_before() {
    let mut book = Book::default();
    let start = Local::now();
    keep_failing(&mut book, start, 120);
    let count = book.lines().len();
    // A minute with fewer than SLOWED lines, then a burst.
    let calm = start + TimeDelta::seconds(150);
    book.add_at(calm, Level::Info, "displays", "Calm");
    let later = calm + TimeDelta::seconds(61);
    for i in 0..A_MINUTE {
        book.add_at(later, Level::Info, "displays", &format!("Line {i}"));
    }
    assert!(book.lines().len() >= count + A_MINUTE);
    assert_eq!(
        book.lines().last().unwrap().text,
        format!("Line {}", A_MINUTE - 1)
    );
}

#[test]
fn memory_drops_from_the_part_with_the_most_lines() {
    let folder = temporary();
    let mut book = Book::default();
    let start = Local::now();
    book.add_at(start, Level::Info, "music", "Early");
    for i in 0..LINES + 10 {
        let at = start + TimeDelta::seconds(i as i64);
        book.add_at(at, Level::Info, "app", &format!("Line {i}"));
    }
    assert_eq!(book.lines().len(), LINES);
    assert_eq!(book.lines()[0].text, "Early");
    assert_eq!(book.lines()[1].text, "Line 11");
    // Also when there is more in the files than fits.
    book.open(&folder).unwrap();
    let mut next = Book::default();
    next.open(&folder).unwrap();
    assert_eq!(next.lines()[0].text, "Early");
    assert_eq!(next.lines().len(), LINES);
}
