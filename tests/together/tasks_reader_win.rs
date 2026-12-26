use margo_app::tasks::reader::win::*;

fn process(id: u32, parent: u32, name: &str, start: i64) -> Process {
    Process {
        id,
        parent,
        name: name.into(),
        start,
        ..Default::default()
    }
}

#[test]
fn helpers_count_for_the_app_that_started_them() {
    let all = [
        process(10, 5, "explorer.exe", 1),
        process(20, 10, "code.exe", 5),
        process(21, 20, "code.exe", 6),
        process(22, 21, "node.exe", 7),
        process(30, 10, "steam.exe", 5),
        process(31, 30, "steamwebhelper.exe", 6),
        // A game has a window of its own.
        process(32, 30, "game.exe", 9),
        // Number 20 was somebody else when this one started.
        process(40, 20, "old.exe", 2),
    ];
    let windowed = ["code.exe", "game.exe", "steam.exe"].map(String::from);
    let found = owners(&all, &windowed);
    let of = |id: u32| found[&id].as_str();
    assert_eq!([of(20), of(21), of(22)], ["code.exe"; 3]);
    assert_eq!([of(30), of(31)], ["steam.exe"; 2]);
    assert_eq!(
        [of(32), of(40), of(10)],
        ["game.exe", "old.exe", "explorer.exe"]
    );
}
