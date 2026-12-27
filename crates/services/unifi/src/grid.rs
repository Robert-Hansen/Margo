//! How the pictures of cameras lie. Only those with a place are fetched.

/// Between two pictures.
pub const GAP: f32 = 12.;
/// The least height of a picture among others.
const PICTURE: f32 = 150.;

/// How many pictures beside each other show the most, and in how many rows.
pub fn grid(w: f32, h: f32, count: usize) -> [usize; 2] {
    let count = count.clamp(1, 4);
    let most = (((h + GAP) / (PICTURE + GAP)).floor() as usize).max(1);
    let size = |across: usize| {
        let down = count.div_ceil(across).min(most);
        let cw = (w + GAP) / across as f32 - GAP;
        let ch = (h + GAP) / down as f32 - GAP;
        // As much of a wide picture as fits.
        (cw.min(ch * 16. / 9.), across.min(count) * down)
    };
    let better = |a: &usize, b: &usize| {
        let score = |n: usize| {
            let (wide, shown) = size(n);
            wide * wide * shown.min(count) as f32
        };
        score(*a).total_cmp(&score(*b))
    };
    let across = (1..=count).max_by(better).unwrap_or(1);
    [across, count.div_ceil(across).min(most)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_fill_their_widget() {
        assert_eq!(grid(1200., 640., 4), [2, 2]);
        assert_eq!(grid(2400., 640., 3), [3, 1]);
        assert_eq!(grid(520., 640., 4), [1, 4]);
        assert_eq!(grid(400., 220., 4), [1, 1]);
        assert_eq!(grid(400., 220., 0), [1, 1]);
    }
}
