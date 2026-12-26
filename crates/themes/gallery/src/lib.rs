//! The themes of Margo, in the order they are shown. A new theme is a crate beside this one, a
//! line in `Cargo.toml` and a line here.
use margo_themes_base::themes::{self, Theme};

pub static ALL: [Theme; 12] = [
    Theme(&margo_themes_neptune::Neptune),
    Theme(&margo_themes_earthrise::Earthrise),
    Theme(&margo_themes_aurora::Aurora),
    Theme(&margo_themes_horizon::Horizon),
    Theme(&margo_themes_star_chart::StarChart),
    Theme(&margo_themes_blocks::Blocks),
    Theme(&margo_themes_departures::Departures),
    Theme(&margo_themes_instrument::Instrument),
    Theme(&margo_themes_pixel::Pixel),
    Theme(&margo_themes_cassette::Cassette),
    Theme(&margo_themes_night_market::NightMarket),
    Theme(&margo_themes_night_drive::NightDrive),
];

/// Makes them known to the app.
pub fn install() {
    themes::install(&ALL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use margo_themes_base::themes::{Looks, Scene, Sky, contrast, from_list, hex};
    use margo_themes_blocks::CYCLE;

    #[test]
    fn merged_themes_live_on() {
        install();
        let old = ["Rings", "Midnight", "Horizon", "Instrument night"].map(String::from);
        assert_eq!(
            from_list(&old, &[0, 1, 2, 3]),
            Looks::from([
                (0, Theme::called("neptune")),
                (1, Theme::called("horizon")),
                (2, Theme::called("horizon")),
                (3, Theme::called("instrument"))
            ])
        );
    }

    #[test]
    fn text_is_readable_on_every_block() {
        for [ground, fore, _] in CYCLE {
            assert!(contrast(hex(ground), hex(fore)) > 4., "{ground:x}");
        }
        install();
        for theme in ALL
            .iter()
            .copied()
            .filter(|t| *t != Theme::called("blocks"))
        {
            let places = (0..6).flat_map(|i| [(10, i, 0.), (35, i, 0.), (35, i, 6.)]);
            let noon = Sky {
                hour: 13.,
                ..Sky::DUSK
            };
            let skies = [Sky::DUSK, noon];
            for ((kind, i, y), sky) in places.flat_map(|p| skies.map(|sky| (p, sky))) {
                let scene = Scene::new(theme).under(sky).at(kind, i, [0., y, 12., 6.]);
                assert!(contrast(scene.ground, scene.fore) > 10., "{theme:?} text");
                assert!(
                    contrast(scene.ground, scene.accent) > 3.9,
                    "{theme:?} accent"
                );
                assert!(
                    contrast(scene.ground, scene.second()) > 3.,
                    "{theme:?} chart"
                );
            }
        }
    }
}
