pub use margo_ui_tasks::screens::*;

use super::*;

pub fn begin(s: &mut Deck, p: usize) {
    s.sidebar.draft = rune::TextEdit::new(display_name(s, p));
    s.sidebar.rename = Some(p);
}

pub fn duplicate(s: &mut Deck, p: usize, tx: &mut Tx) {
    copy_screen(s, p);
    tx.scroll_into_view(row_key(s, s.page));
}

pub fn copy_screen(s: &mut Deck, p: usize) {
    let mut list = s.layouts[p].clone();
    for r in &mut list {
        if kinds::is_own(r.kind) {
            let id = layout::fresh_id();
            if kinds::is_picture(r.kind) {
                s.tools.duplicate(r.id, id)
            }
            s.work.copy(r.id, id);
            r.id = id;
        }
    }
    let base = display_name(s, p);
    let mut n = 1;
    let title = loop {
        let suffix = if n == 1 {
            t!("screens-copy-suffix").to_owned()
        } else {
            format!("{} {n}", t!("screens-copy-suffix"))
        };
        let candidate = base
            .chars()
            .take(MAX_NAME - suffix.len())
            .collect::<String>()
            + &suffix;
        if !(0..s.layouts.len()).any(|i| display_name(s, i) == candidate) {
            break candidate;
        }
        n += 1;
    };
    let id = s.names.iter().copied().max().unwrap_or(2).max(2) + 1;
    if let Some(theme) = s.looks.get(&s.names[p]).copied() {
        s.looks.insert(id, theme);
    }
    s.names.insert(p + 1, id);
    s.sidebar.titles.insert(p + 1, title);
    s.layouts.insert(p + 1, list);
    s.edit.shift_undo(p + 1);
    s.swipe = Swipe::new(s.layouts.len());
    s.panel = p + 3;
    select_page(s, p + 1);
    save(s);
    scenes::follow_screens(s, |page| Some(page + usize::from(page > p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_keeps_media_independent() {
        let mut s = init();
        layout::media_scene(&mut s);
        s.sidebar.titles[0] = "Film".into();
        copy_screen(&mut s, 0);
        assert_eq!(s.page, 1);
        assert_eq!(display_name(&s, 1), "Film copy");
        assert_ne!(s.layouts[0][0].id, s.layouts[1][0].id);
        assert_ne!(s.layouts[1][0].id, s.layouts[1][1].id);
        copy_screen(&mut s, 0);
        assert_eq!(display_name(&s, 1), "Film copy 2");
        assert_eq!(s.layouts.len(), s.sidebar.titles.len());
    }
}
