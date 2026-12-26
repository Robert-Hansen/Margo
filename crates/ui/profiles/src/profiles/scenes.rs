//! Scenes for pictures and tests.
use super::*;

pub fn scene(s: &mut Deck) {
    s.panel = PROFILES;
    for (i, name) in ["Gaming", "Development"].into_iter().enumerate() {
        s.profiles.book.profiles.push(Profile {
            id: i as u64 + 1,
            name: name.into(),
            key: (0, 0),
        })
    }
    s.profiles.book.rules = vec![
        Rule {
            first: Condition {
                trigger: Trigger::Running,
                mode: MatchMode::Contains,
                pattern: "game.exe".into(),
            },
            more: vec![],
            any: false,
            target: 1,
            off: false,
        },
        Rule {
            first: Condition {
                trigger: Trigger::Focused,
                mode: MatchMode::Contains,
                pattern: "Code.exe".into(),
            },
            more: vec![],
            any: false,
            target: 2,
            off: false,
        },
    ];
}

pub fn delete_scene(s: &mut Deck) {
    scene(s);
    s.profiles.current = 1;
    s.profile = s.profiles.book.profiles[1].id;
    request_delete(s)
}

pub fn regex_scene(s: &mut Deck) {
    scene(s);
    editor_scene(s);
    s.profiles.kind = 2;
    s.profiles.mode = MatchMode::Regex;
    s.profiles.pattern = rune::TextEdit::new("Zoom|Teams");
    s.profiles.apps.titles = vec!["Zoom Meeting".to_owned(), "Microsoft Teams".to_owned()]
}

pub fn multi_scene(s: &mut Deck) {
    scene(s);
    s.profiles.edit_rule(1);
    s.profiles.add_condition();
    s.profiles.pattern = rune::TextEdit::new("Margo");
    s.profiles.apps.titles = vec!["Margo - Visual Studio Code".to_owned()];
}

pub fn editor_scene(s: &mut Deck) {
    s.profiles.building = true;
    s.profiles.target = 1
}

pub fn menu_scene(s: &mut Deck) {
    s.profiles.actions = true
}
