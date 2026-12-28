use super::*;
use chrono::TimeZone;
use margo_platform::profiles;
use std::{fs, path::PathBuf};

const MAIL: &str = "Mail";
const GAME: &str = "Game";

/// Seconds since 1970 of a time on 10 March 2026, or on the day after from 24:00 on.
fn at(hours: u32, minutes: u32) -> i64 {
    let day = Local.with_ymd_and_hms(2026, 3, 10 + hours / 24, hours % 24, minutes, 0);
    day.unwrap().timestamp()
}

fn day(number: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, number).unwrap()
}

/// Looks once a second, with somebody at the keys all the time.
fn work(time: &mut Time, program: &str, from: i64, to: i64) {
    for now in from..=to {
        time.second(now, 0, Some(program.into()))
    }
}

fn seconds(time: &Time, date: NaiveDate, program: &str) -> u32 {
    let program = time.kept.day(date).and_then(|day| day.find(program));
    program.map_or(0, |p| p.seconds)
}

/// A settings folder of its own, for tests with a file.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("margo-day-{name}-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
    folder
}

#[test]
fn each_program_gets_its_own_time() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    work(&mut time, GAME, at(9, 10), at(9, 30));
    assert_eq!(seconds(&time, day(10), MAIL), 600);
    assert_eq!(seconds(&time, day(10), GAME), 1200);
    let today = time.kept.day(day(10)).unwrap();
    assert_eq!(today.whole(), 1800);
    assert_eq!(today.ranked()[0].name, GAME);
    let blocks = today.blocks([0, 1440], 1, None);
    let ends: Vec<_> = blocks.iter().map(|b| [b.from, b.to]).collect();
    assert_eq!(ends, [[540, 550], [550, 570]]);
}

#[test]
fn midnight_begins_a_new_day() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(23, 50), at(24, 20));
    assert_eq!(seconds(&time, day(10), MAIL), 600);
    assert_eq!(seconds(&time, day(11), MAIL), 1200);
    let blocks = |date| time.kept.day(date).unwrap().blocks([0, 1440], 1, None);
    assert_eq!(blocks(day(10))[0].from, 23 * 60 + 50);
    assert_eq!((blocks(day(11))[0].from, blocks(day(11))[0].to), (0, 20));
}

#[test]
fn away_does_not_count_from_the_last_key_on() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    // The keys rest, and the program stays in front.
    for now in at(9, 10)..=at(9, 40) {
        time.second(now, now - at(9, 10), Some(MAIL.into()))
    }
    assert_eq!(seconds(&time, day(10), MAIL), 600);
    work(&mut time, MAIL, at(9, 41), at(9, 42));
    assert_eq!(seconds(&time, day(10), MAIL), 660);
}

#[test]
fn reading_for_a_while_counts() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    for now in at(9, 10)..at(9, 14) {
        time.second(now, now - at(9, 10), Some(MAIL.into()))
    }
    // Only a key says that somebody was there.
    assert_eq!(seconds(&time, day(10), MAIL), 600);
    time.second(at(9, 14), 0, Some(MAIL.into()));
    assert_eq!(seconds(&time, day(10), MAIL), 840);
}

#[test]
fn somebody_who_is_never_away_counts_without_keys() {
    let mut time = Time::default();
    time.kept.away = 0;
    for now in at(9, 0)..=at(11, 0) {
        time.second(now, now - at(9, 0), Some(MAIL.into()))
    }
    assert_eq!(seconds(&time, day(10), MAIL), 7200);
}

#[test]
fn a_locked_computer_does_not_count() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    for now in at(9, 10)..=at(9, 12) {
        time.second(now, 0, None)
    }
    assert_eq!(time.kept.day(day(10)).unwrap().whole(), 600);
}

#[test]
fn sleep_does_not_count() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    work(&mut time, MAIL, at(12, 0), at(12, 5));
    // The clock is put back, as for the end of summer.
    work(&mut time, MAIL, at(11, 30), at(11, 31));
    assert_eq!(seconds(&time, day(10), MAIL), 960);
    // It fell asleep with nobody there, and nobody woke it.
    time.second(at(11, 33), 60, Some(MAIL.into()));
    time.second(at(16, 0), at(16, 0) - at(11, 31), Some(MAIL.into()));
    assert_eq!(seconds(&time, day(10), MAIL), 960);
}

#[test]
fn a_program_that_is_left_out_goes_and_stays_away() {
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    work(&mut time, GAME, at(9, 10), at(9, 20));
    time.kept.leave_out(MAIL);
    work(&mut time, MAIL, at(9, 20), at(9, 30));
    let today = time.kept.day(day(10)).unwrap();
    assert!(today.find(MAIL).is_none());
    let blocks = today.blocks([0, 1440], 1, None);
    assert_eq!((blocks.len(), blocks[0].from), (1, 550));
    assert_eq!(today.program(blocks[0].program).name, GAME);
    assert_eq!(time.kept.names(), [GAME]);
}

#[test]
fn old_days_are_dropped() {
    let mut kept = Kept::default();
    kept.keep = 2;
    for number in 8..=10 {
        kept.day_mut(day(number)).add(MAIL, 540, 60)
    }
    assert!(kept.clean(day(10)) && !kept.clean(day(10)));
    let left: Vec<_> = kept.days().iter().map(|day| day.date).collect();
    assert_eq!(left, [day(9), day(10)]);
    assert!(kept.clean(day(20)) && kept.days().is_empty());
}

#[test]
fn old_days_go_from_the_file_also_when_it_is_off() {
    let folder = folder("old");
    let mut kept = Kept::default();
    kept.day_mut(day(10)).add(MAIL, 540, 60);
    kept.save();
    let file = || fs::read_to_string(folder.join("day.json")).unwrap();
    assert!(file().contains(MAIL));
    Time::default().follow(false, || Duration::ZERO);
    assert!(!file().contains(MAIL));
    fs::remove_dir_all(&folder).unwrap()
}

#[test]
fn the_file_brings_back_the_day() {
    let folder = folder("file");
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    work(&mut time, GAME, at(9, 10), at(9, 20));
    time.finish();
    let kept = Kept::load();
    let (old, new) = (time.kept.day(day(10)).unwrap(), kept.day(day(10)).unwrap());
    assert_eq!(old.whole(), new.whole());
    let blocks = |day: &Day| day.blocks([0, 1440], 1, None);
    assert_eq!(blocks(old), blocks(new));
    assert!(time.erase() && time.kept.days().is_empty());
    let text = fs::read_to_string(folder.join("day.json")).unwrap();
    assert!(!text.contains(MAIL));
    fs::remove_dir_all(&folder).unwrap()
}

#[test]
fn a_damaged_file_leaves_no_times_behind() {
    let folder = folder("damaged");
    fs::write(folder.join("day.json"), r#"{"days":[{"name":"Mail""#).unwrap();
    assert!(Kept::load().days().is_empty());
    let files = fs::read_dir(&folder).unwrap();
    let text = files.map(|file| fs::read_to_string(file.unwrap().path()).unwrap());
    assert!(text.collect::<String>().find(MAIL).is_none());
    fs::remove_dir_all(&folder).unwrap()
}

#[test]
fn erasing_works_or_says_so() {
    let folder = folder("erase");
    let file = folder.join("day.json");
    let mut time = Time::default();
    work(&mut time, MAIL, at(9, 0), at(9, 10));
    time.finish();
    // Settings of a newer Margo are not written, but the person wants the times gone.
    profiles::hold();
    assert!(time.erase() && !file.exists());
    // A folder in its place cannot be erased like a file.
    work(&mut time, MAIL, at(10, 0), at(10, 10));
    fs::create_dir(&file).unwrap();
    assert!(!time.erase() && !time.kept.days().is_empty());
    fs::remove_dir_all(&folder).unwrap()
}

#[test]
fn a_strange_file_does_not_stop_it() {
    let text = r#"{"days":[{"date":"2026-03-10","programs":[{"name":"Mail","seconds":60,"color":99}],
        "runs":[[540,1,0],[600,5,7],[1439,900,0],[9000,1,0]]}]}"#;
    let kept: Kept = serde_json::from_str(text).unwrap();
    let blocks = kept.days()[0].blocks([0, 1440], 1, None);
    assert_eq!(
        blocks.iter().map(|b| b.from).collect::<Vec<_>>(),
        [540, 1439]
    );
}

#[test]
fn a_short_pause_is_no_break() {
    let mut time = Time::sample();
    let today = time.day(0).unwrap();
    assert_eq!(time.longest(today), Some([540, 735]));
    let mut day = Day::new(day(10));
    for minute in [540, 541, 545, 550, 560] {
        day.add(MAIL, minute, 60)
    }
    assert_eq!(day.longest(5), Some([540, 551]));
    assert_eq!(day.longest(2), Some([540, 542]));
    time.kept.away = 0;
    assert_eq!(time.longest(&day), Some([540, 551]));
}

#[test]
fn wide_steps_show_who_had_most_and_never_lose_the_chosen_one() {
    let mut day = Day::new(day(10));
    for minute in 540..550 {
        day.add(if minute == 543 { GAME } else { MAIL }, minute, 60)
    }
    let names = |only| {
        let blocks = day.blocks([540, 550], 5, only);
        let name = |b: &Block| day.program(b.program).name.clone();
        blocks.iter().map(name).collect::<Vec<_>>()
    };
    assert_eq!(names(None), [MAIL]);
    assert_eq!(names(Some(GAME)), [GAME, MAIL]);
}

#[test]
fn programs_keep_their_colour() {
    let time = Time::sample();
    let color = |back: u32, name| time.day(back).unwrap().find(name).unwrap().color;
    for name in ["Code editor", "Blender", "Browser", "Space Racer"] {
        assert!(color(0, name).is_some());
        assert_eq!(color(0, name), color(1, name));
    }
    let time = Time::long();
    let day = time.day(0).unwrap();
    let mut colors: Vec<_> = day.ranked().iter().filter_map(|p| p.color).collect();
    colors.sort_unstable();
    assert_eq!(colors, (0..COLORS).collect::<Vec<_>>());
}
