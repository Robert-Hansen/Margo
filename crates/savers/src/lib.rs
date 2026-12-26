//! What the display shows while nobody is around. Each screensaver tells the time, which wanders
//! slowly so that no part of the display shows the same thing for hours.
mod cat;
mod digits;
mod koi;
mod lava;
mod lighthouse;
mod pen;
mod starlings;

use digits::{Hand, letters, time};
use margo_themes_base::prelude::*;
use pen::{Page, Pen, cut, ease, spin};
use rune::{Area, FillRule, Path, ShapeGradient as Gradient};

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Saver {
    Koi,
    Starlings,
    Lighthouse,
    Lava,
    Cat,
}

impl Saver {
    pub const ALL: [Self; 5] = [
        Self::Koi,
        Self::Starlings,
        Self::Lighthouse,
        Self::Lava,
        Self::Cat,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Koi => t!("savers-koi"),
            Self::Starlings => t!("savers-starlings"),
            Self::Lighthouse => t!("savers-lighthouse"),
            Self::Lava => t!("savers-lava"),
            Self::Cat => t!("savers-cat"),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Koi => t!("savers-koi-about"),
            Self::Starlings => t!("savers-starlings-about"),
            Self::Lighthouse => t!("savers-lighthouse-about"),
            Self::Lava => t!("savers-lava-about"),
            Self::Cat => t!("savers-cat-about"),
        }
    }

    /// The whole picture, which moves where `motion::moving` says so. `now` is the time in digits
    /// and a colon.
    pub fn draw(self, now: &str, w: f32, h: f32) -> El {
        let page = Page::new(w, h);
        let layers = match self {
            Self::Koi => koi::draw(page, now),
            Self::Starlings => starlings::draw(page, now),
            Self::Lighthouse => lighthouse::draw(page, now),
            Self::Lava => lava::draw(page, now),
            Self::Cat => cat::draw(page, now),
        };
        el().size(w, h)
            .clip_rounded(0.)
            .label(now.to_owned())
            .children(layers.into_iter().map(El::a11y_hidden))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_fits_every_display() {
        for (w, h) in [
            (2560., 720.),
            (720., 2560.),
            (1920., 1080.),
            (800., 480.),
            (1024., 1024.),
            (180., 51.),
        ] {
            let page = Page::new(w, h);
            assert!(page.wide >= 639. && page.high >= 359., "{w} {h}");
            for saver in Saver::ALL {
                saver.draw("20:48", w, h);
            }
        }
    }
}
