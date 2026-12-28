use super::*;

#[test]
fn a_game_becomes_one_line_of_history() {
    let mut c = Counter::default();
    let game = |full| Some((7, "Racer".to_owned(), full));
    let mut at = 0;
    for second in 0..100 {
        for i in 0..100 {
            // Two pictures in each second take longer.
            at += if i % 50 == 0 {
                SECOND / 20
            } else {
                SECOND / 104
            };
            c.add(7, at);
        }
        c.second(game(second != 50), |_| true, at);
    }
    let s = c.session.as_ref().unwrap();
    assert!(s.sure == SURE && s.paces.len() > 90);
    // Another window in front does not end it.
    c.second(Some((9, "notepad".into(), false)), |_| true, at);
    assert!(c.session.is_some());
    let done = c.session.take().unwrap().finish(5).unwrap();
    assert!((85. ..=105.).contains(&done.average), "{}", done.average);
    assert!((18. ..=22.).contains(&done.low), "{}", done.low);
    assert_eq!((done.line.len(), done.at), (POINTS, 5));
    let list = serde_json::to_vec(&vec![done.clone()]).unwrap();
    assert_eq!(serde_json::from_slice::<Vec<Game>>(&list).unwrap(), [done]);
}

#[test]
fn short_or_slow_programs_are_not_games() {
    let mut c = Counter {
        denied: true,
        ..Default::default()
    };
    for _ in 0..10 {
        c.second(Some((7, "vlc".into(), true)), |_| true, 0);
        c.second(Some((8, "notes".into(), false)), |_| true, 0);
    }
    assert!(c.session.is_none());
    for _ in 0..3 {
        c.second(Some((8, "racer".into(), true)), |_| true, 0)
    }
    assert_eq!(c.session.as_ref().unwrap().sure, SURE);
    assert!(c.session.take().unwrap().finish(0).is_none());
}

#[test]
fn counts_the_last_second_and_the_slow_pictures() {
    let mut c = Counter::default();
    for i in 0..500 {
        // A hundred each second, with one long wait in every fifty.
        c.add(7, i * SECOND / 100 + (i / 50) * SECOND / 20);
    }
    let last = *c.shown.as_ref().unwrap()[&7].back().unwrap();
    let pace = c.pace(7, last + SECOND).unwrap();
    assert!((90. ..=100.).contains(&pace.fps), "{pace:?}");
    assert!((15. ..=18.).contains(&pace.low), "{pace:?}");
    assert!(c.pace(7, last + 4 * SECOND).is_none() && c.pace(8, last).is_none());
    c.add(7, last + 2 * KEEP);
    assert_eq!(c.shown.as_ref().unwrap()[&7].len(), 1);
}

#[test]
fn games_of_macos() {
    let plist = |kind: &str| {
        let text = format!("<string>public.app-category.{kind}</string>").into_bytes();
        move |file: String| {
            assert_eq!(file, "/Applications/Chess.app/Contents/Info.plist");
            Some(text.clone())
        }
    };
    let path = "/Applications/Chess.app/Contents/MacOS/Chess";
    assert!(is_game(path, plist("board-games")) && is_game(path, plist("games")));
    assert!(!is_game(path, plist("video")));
    assert!(!is_game("/usr/bin/top", |_| None));
    assert!(is_game("/Users/a/steamapps/common/Racer/racer", |_| None));
}

#[test]
fn finds_the_processor_temperature() {
    let sensor = |key: &str, short: &str, value, unit| devices::Sensor {
        key: key.into(),
        name: short.into(),
        short: short.into(),
        value: Some(value),
        unit,
        max: 100.,
    };
    let all = [
        sensor("hw:/gpu/0/temperature/0", "GPU Core", 50., "°C"),
        sensor("hw:/amdcpu/0/temperature/3", "CCD1", 55., "°C"),
        sensor("hw:/amdcpu/0/temperature/2", "Core (Tctl/Tdie)", 61., "°C"),
        sensor("hw:/amdcpu/0/load/0", "CPU Total", 9., "%"),
    ];
    assert_eq!(processor(&all), Some(61.));
    assert_eq!(processor(&all[..1]), None);
    assert!(!plays("Chrome") && !plays("") && plays("witcher3"));
}

#[cfg(windows)]
#[test]
#[ignore = "Listens to the programs that run on this computer"]
fn reads_real_frames() {
    let (denied, seen) = system::try_it();
    println!("denied {denied}, programs {seen}");
    assert!(!denied && seen > 0);
}

#[test]
fn old_games_survive_a_file_that_cannot_be_read() {
    let file = std::env::temp_dir().join(format!("margo-games-{}", std::process::id()));
    let broken = std::env::temp_dir().join(format!("margo-games-{}.broken", std::process::id()));
    let game = |name: &str| Game {
        name: name.into(),
        at: 1,
        seconds: 90,
        average: 60.,
        low: 40.,
        line: vec![],
    };
    let names = |c: &Counter| -> Vec<String> {
        let list = c.history.iter().flatten();
        list.map(|g| g.name.clone()).collect()
    };
    // A folder in its place cannot be read, like a file that is locked.
    std::fs::create_dir(&file).unwrap();
    let mut c = Counter::default();
    c.note(game("lost"), &file);
    assert!(c.history.is_none());
    std::fs::remove_dir(&file).unwrap();
    profiles::replace(&file, &serde_json::to_vec(&[game("old")]).unwrap()).unwrap();
    c.note(game("new"), &file);
    let mut again = Counter::default();
    again.load(&file);
    assert_eq!(names(&again), ["new", "old"]);
    // Half a file is put aside.
    std::fs::write(&file, b"[{\"name\"").unwrap();
    let mut c = Counter::default();
    c.note(game("next"), &file);
    assert_eq!(names(&c), ["next"]);
    assert_eq!(std::fs::read(&broken).unwrap(), b"[{\"name\"");
    std::fs::remove_file(&file).unwrap();
    std::fs::remove_file(&broken).unwrap();
}

#[test]
fn counting_begins_again_when_it_ends_by_itself() {
    let mut c = Counter {
        on: true,
        runs: 2,
        ..Default::default()
    };
    c.ended(1);
    assert!(c.on, "a newer one counts");
    c.denied = true;
    c.ended(2);
    assert!(c.on, "nobody may count");
    c.denied = false;
    c.ended(2);
    assert!(!c.on);
}
