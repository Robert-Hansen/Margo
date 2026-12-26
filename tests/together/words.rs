//! Looks at the text in every scene.
use crate::*;
use rune::{Env, Runtime};

/// The text and the spoken names in all scenes of a window, each with its scene.
fn words(
    scenes: &[(&'static str, fn(&mut Deck))],
    draw: fn(&Deck, &mut Cx<Deck>) -> El,
    size: (f32, f32),
) -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    for &(name, make) in scenes {
        let mut s = init();
        make(&mut s);
        let mut rt = Runtime::new(s, draw, size, Env::new(true, 1.));
        rt.frame(0.);
        rt.frame(1.);
        for e in rt.elements() {
            all.extend(e.text.into_iter().chain(e.label).map(|t| (name, t)))
        }
    }
    all
}

/// An id that nobody looked up, such as `common-minutes 25`.
fn is_id(word: &str) -> bool {
    word.contains('-') && language::named(word) != word
}

#[test]
fn no_scene_shows_the_id_of_a_text() {
    let mut bad = Vec::new();
    std::thread::scope(|scope| {
        let runs: Vec<_> = language::all()
            .into_iter()
            .flat_map(|(tag, _)| [(tag, true), (tag, false)])
            .map(|(tag, main)| {
                scope.spawn(move || {
                    language::choose(tag);
                    let mut words = if main {
                        words(previews::WINDOW, view, (1280., 800.))
                    } else {
                        words(previews::DISPLAY, overlay, (1280., 360.))
                    };
                    words.retain(|w| is_id(&w.1));
                    words
                })
            })
            .collect();
        for run in runs {
            bad.extend(run.join().expect("scenes that can be drawn"))
        }
    });
    assert!(bad.is_empty(), "{bad:?}")
}
