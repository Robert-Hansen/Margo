//! Display themes. Every screen can have its own: a background, a palette, a card and its own
//! drawing for the sensors and the clock. A screen without one keeps the look from Own style.
pub use margo_look::themes::*;
pub use margo_look::themes::{accent, shows};
pub use motion::moving;

use super::*;

/// The sky over the place that was set for the weather.
pub fn sky(s: &Deck) -> Sky {
    let weather = s.data.weather.as_ref();
    Sky::over(weather.map(|v| (v.rise.as_str(), v.set.as_str())))
}

/// Everything a screen shows is drawn in here.
pub fn on_screen<T>(s: &Deck, page: usize, draw: impl FnOnce() -> T) -> T {
    let scene = |theme| Scene::new(theme).under(sky(s));
    within(of(s, page).map(scene), draw)
}

/// One widget of a screen, the `i`th.
pub fn on_widget<T>(item: layout::Widget, i: usize, draw: impl FnOnce() -> T) -> T {
    within(
        now().map(|scene| {
            let tall = item.tall;
            Scene { tall, ..scene }.at(item.kind, i, item.cells())
        }),
        draw,
    )
}

pub fn of(s: &Deck, page: usize) -> Option<Theme> {
    // What happens by itself can stand in for the theme of every screen.
    let now = s.scenes.wish.theme;
    TRY.get()
        .unwrap_or_else(|| now.or_else(|| s.looks.get(s.names.get(page)?).copied()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_with_the_screens_and_skipped_by_old_files() {
        let mut s = init();
        s.looks = Looks::from([(1, Theme::called("blocks")), (2, Theme::called("neptune"))]);
        let mut bytes = vec![7; 29];
        layout::encode(&s.layouts, &mut bytes);
        let old = |bytes: &[u8]| {
            let mut file = bytes.to_vec();
            screens::write_titles(&mut file, &s.sidebar.titles);
            file.extend(b"NAME");
            for n in &s.names {
                file.extend((*n as u32).to_le_bytes())
            }
            file
        };
        assert!(read(&old(&bytes), &s.names).is_empty());
        let mut with = bytes.clone();
        write(&mut with, &s.looks, &s.names);
        let file = old(&with);
        assert_eq!(read(&file, &s.names), s.looks);
        // The parts older versions read are still where they were.
        assert_eq!(layout::decode(&file[29..]).unwrap(), s.layouts);
        assert_eq!(screens::read_titles(&file, 3), s.sidebar.titles);
        // A theme from a newer version, or a damaged file, gives the original look.
        assert!(from_list(&["Nebula".into()], &[0]).is_empty());
        for cut in 0..file.len() {
            read(&file[cut..], &s.names);
            read(&file[..cut], &s.names);
        }
    }

    #[test]
    fn the_sky_passes_slowly_from_day_to_night() {
        margo_themes_gallery::install();
        let at = |hour: f32, rise: f32, set: f32| Sky { hour, rise, set };
        assert_eq!(at(13., 7., 16.).light(), [1., 0.]);
        assert_eq!(at(0.5, 7., 16.).light(), [0., 1.]);
        assert_eq!(at(16., 7., 16.).light(), [0., 0.]);
        assert!(at(7., 7., 16.).sun() && !at(16., 7., 16.).sun());
        assert_eq!(at(11.5, 7., 16.).along(), 0.5);
        assert_eq!(at(23.5, 7., 16.).along(), 0.5);
        for (rise, set) in [(7., 16.), (6., 20.), (4.5, 22.75)] {
            let mut last: Option<[Color; 2]> = None;
            for minute in 0..=1440 {
                let sky = at((minute % 1440) as f32 / 60., rise, set);
                assert!((0. ..=1.).contains(&sky.along()));
                let scene = Scene::new(Theme::called("horizon")).under(sky);
                assert!(contrast(scene.ground, scene.fore) > 10., "{sky:?}");
                assert!(contrast(scene.ground, scene.accent) > 7., "{sky:?}");
                // White text lies on the upper half of the sky.
                let upper = sky.dye(0x345580);
                assert!(contrast(upper, scene.fore) > 5., "{sky:?}");
                let now = [scene.ground, sky.dye(0xF0B486)];
                if let Some(last) = last {
                    for (a, b) in last.iter().zip(now) {
                        let step = (a.r - b.r)
                            .abs()
                            .max((a.g - b.g).abs())
                            .max((a.b - b.b).abs());
                        assert!(step < 0.035, "a jump of {step} at {sky:?}");
                    }
                }
                last = Some(now);
            }
        }
    }

    #[test]
    fn colors_do_not_leak_out_of_a_screen() {
        let mut s = init();
        let plain = ink(0.5);
        s.looks.insert(s.names[0], Theme::called("blocks"));
        on_screen(&s, 0, || {
            assert_ne!(ink(0.99), rune::oklcha(0.99, 0.005, 260., 1.));
            outside(|| assert_eq!(ink(0.5), plain));
            assert!(now().is_some());
        });
        assert_eq!(ink(0.5), plain);
        on_screen(&s, 1, || assert!(now().is_none()));
    }

    #[test]
    fn a_widget_color_that_cannot_be_seen_gives_way() {
        let mut s = init();
        let white = hex(0xFFFFFF);
        assert!(shows(white), "without a theme every color counts");
        s.looks.insert(s.names[0], Theme::called("blocks"));
        on_screen(&s, 0, || {
            assert!(!shows(white));
            assert!(shows(hex(0xDC3B26)));
        });
        s.looks.insert(s.names[0], Theme::called("pixel"));
        on_screen(&s, 0, || {
            assert!(shows(white));
            assert_ne!(on_accent(accent().unwrap()), Some(ink(0.99)));
        });
    }
}
