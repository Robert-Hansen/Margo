use crate::*;
use std::fs;

#[test]
fn old_settings_open_as_a_deck_after_migration() {
    let source =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/upgrade/src/fixtures");
    for fixture in fs::read_dir(source).unwrap().flatten() {
        let version = fixture.file_name();
        if version.to_string_lossy().parse::<usize>().is_err() {
            continue;
        }
        let folder = std::env::temp_dir().join(format!(
            "margo-format-{}-{}",
            std::process::id(),
            version.to_string_lossy()
        ));
        fs::create_dir(&folder).unwrap();
        margo_upgrade::snapshot(&fixture.path(), &folder).unwrap();
        assert!(!matches!(
            margo_upgrade::upgrade(&folder).unwrap(),
            margo_upgrade::Found::Newer(_)
        ));
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    profiles::ROOT.with(|root| root.set(folder.clone()).unwrap());
                    let deck = init();
                    assert_eq!(deck.layouts, vec![vec![]]);
                    assert!(profiles::broken().is_empty());
                    // Screens that cannot be read take neither the theme nor the options along.
                    let mut half: Vec<u8> = (0..12).collect();
                    half.push(2);
                    half.extend([0, 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
                    half.extend(b"GRID6");
                    fs::write(folder.join("layout.bin"), half).unwrap();
                    let deck = init();
                    assert_eq!((deck.theme, deck.options.colors), (2, 1));
                    assert_eq!(profiles::broken(), ["layout.bin"]);

                    fs::write(folder.join("layout.bin"), b"broken layout").unwrap();
                    let mut deck = init();
                    save(&mut deck);
                    let saved = fs::read(folder.join("layout.bin")).unwrap();
                    assert!(layout_file_ok(&saved));
                    assert_eq!(
                        fs::read(folder.join("layout.bin.broken")).unwrap(),
                        b"broken layout"
                    );
                })
                .join()
                .unwrap();
        });
        fs::remove_dir_all(&folder).unwrap();
    }
}
