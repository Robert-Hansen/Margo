pub use margo_ui_instruments::extras::*;

use super::*;
use crate::playback::Clip;
use rune::SurfaceFit;

pub fn selected_id(s: &Deck) -> u64 {
    s.layouts[s.page].get(s.edit.selected).map_or(0, |r| r.id)
}

pub fn selected_clip(s: &Deck) -> Option<&Clip> {
    s.tools.clip(selected_id(s))
}

pub fn wallpaper(s: &Deck, w: f32, h: f32) -> Option<El> {
    let path = s.tools.paths(WALLPAPER).first()?;
    let base = el().size(w, h).absolute(0., 0.);
    let layer = if let Some(v) = s.tools.clip(WALLPAPER) {
        if matches!(v.player.state(), rune::PlayerState::Failed(_)) {
            return None;
        }
        v.surface(playback::borrows(s), base, w, h, true, 0.)
    } else {
        let image = s.tools.image(s.tools.images.as_ref()?, path, false);
        image.size()?;
        base.pixels_fit(image.pixels(), SurfaceFit::Fill)
    };
    Some(
        el().size(w, h).absolute(0., 0.).child(layer).child(
            el().absolute(0., 0.)
                .size(w, h)
                .fill(ink(0.05).alpha([0., 0.35, 0.65][s.options.ground as usize])),
        ),
    )
}
