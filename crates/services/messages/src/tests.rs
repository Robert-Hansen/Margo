use super::*;

fn names(m: &Messages) -> Vec<&str> {
    m.list().iter().map(|m| m.from.as_str()).collect()
}

fn lines(lines: &[&str]) -> Option<Message> {
    let lines: Vec<_> = lines.iter().map(|l| (*l).to_owned()).collect();
    message(1, "Mail".into(), &lines, 0, String::new())
}

#[test]
fn the_first_line_is_who_wrote_it() {
    let m = lines(&["Ida", " Hello ", "", "Bye"]).unwrap();
    assert_eq!([&*m.from, &*m.text], ["Ida", "Hello\nBye"]);
    let m = lines(&["Something came"]).unwrap();
    assert_eq!([&*m.from, &*m.text], ["Mail", "Something came"]);
    assert!(lines(&["", " "]).is_none());
    assert_eq!(
        lines(&["a", &"b".repeat(9_000)]).unwrap().text.len(),
        LONGEST
    );
}

#[test]
fn what_was_there_before_is_not_new() {
    let mut old = Messages::sample();
    let mut m = Messages::default();
    m.take(old.known.clone(), std::mem::take(&mut old.all));
    assert_eq!((m.list().len(), m.fresh()), (3, 0));
    m.arrive("Noa", "Mail", "Hello");
    assert_eq!((names(&m)[0], m.fresh()), ("Noa", 1));
    m.open(7, m.list()[0].id);
    assert_eq!(m.fresh(), 0);
}

#[test]
fn what_is_done_stays_away_until_the_system_forgot_it() {
    let mut m = Messages::sample();
    m.open(7, 3);
    m.finish(3);
    assert!(m.opened(7).is_none());
    // The same finger once more.
    m.finish(2);
    assert_eq!(names(&m), ["Sam", "Parcel"]);
    // The system still has it, and it is not read again.
    assert!(m.known.contains(&3));
    // Another program took one back.
    m.take(HashSet::from([1, 3]), Vec::new());
    assert_eq!(names(&m), ["Parcel"]);
}

#[test]
fn new_ones_wait_while_it_is_quiet() {
    let mut m = Messages::sample();
    m.hush();
    m.arrive("Noa", "Mail", "Hello");
    assert_eq!(names(&m)[0], "Noa");
    assert_eq!(m.newest().unwrap().from, "Ida");
    m.tell();
    assert_eq!(m.newest().unwrap().from, "Noa");
}

#[test]
fn quiet_ends_by_itself() {
    let shared = Shared::new(Mutex::new(Messages::sample()));
    shared.lock().unwrap().hush();
    follow(&shared, true, true);
    assert!(shared.lock().unwrap().quiet().is_some());
    shared.lock().unwrap().quiet = Some(now());
    follow(&shared, true, true);
    assert!(shared.lock().unwrap().quiet().is_none());
}

#[test]
fn a_new_one_does_not_close_what_somebody_reads() {
    let mut m = Messages::sample();
    m.open(7, 1);
    m.arrive("Noa", "Mail", "Hello");
    assert_eq!(m.opened(7).unwrap().id, 1);
    let long_ago = Instant::now().checked_sub(READING);
    let long_ago = long_ago.expect("a computer that ran for a while");
    m.open.insert(7, (1, long_ago));
    m.arrive("Noa", "Mail", "Are you there?");
    assert!(m.opened(7).is_none());
}

#[test]
fn nothing_is_left_once_it_is_off() {
    let shared = Shared::new(Mutex::new(Messages::sample()));
    follow(&shared, false, false);
    let m = shared.lock().unwrap();
    assert!(m.all.is_empty() && m.known.is_empty() && !m.seen);
}

/// Counts what this computer has and how long that takes. It never prints what they say.
#[cfg(windows)]
#[test]
#[ignore = "reads the notifications of this computer"]
fn windows_tells() {
    let start = Instant::now();
    let (now, new) = system::read(&HashSet::new()).unwrap_or_else(|r| panic!("{r:?}"));
    let first = start.elapsed();
    let start = Instant::now();
    let (_, again) = system::read(&now).unwrap_or_else(|r| panic!("{r:?}"));
    let named = new.iter().filter(|m| !m.app.is_empty()).count();
    println!(
        "{} there, {} read, {named} with a program, {} again, {first:?}, then {:?}",
        now.len(),
        new.len(),
        again.len(),
        start.elapsed()
    );
}
