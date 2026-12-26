pub use margo_ui_profiles::screens::*;

use super::*;

pub fn finish(s: &mut Deck) {
    let name = s.sidebar.draft.text.trim();
    if name.is_empty() || !valid(name) {
        return;
    }
    if let Some(p) = s.sidebar.rename.take() {
        s.sidebar.titles[p] = name.to_owned();
        save(s);
    }
}

pub fn dialog(s: &Deck, k: &Kit, layer: &mut Vec<El>) {
    if s.sidebar.rename.is_none() {
        return;
    }
    let name = s.sidebar.draft.text.trim();
    let disabled = name.is_empty() || !valid(name);
    controls::dialog("rename", t!("commands-rename-screen"), 370.)
        .on_close(|s: &mut Deck| s.sidebar.rename = None)
        .child(
            controls::field(t!("screens-name"), &s.sidebar.draft)
                .placeholder(t!("screens-name"))
                .autofocus()
                .select_all_on_focus(true)
                .on_edit(|s: &mut Deck| &mut s.sidebar.draft)
                .on_submit(|s: &mut Deck, _| finish(s))
                .build(k)
                .key("rename-field"),
        )
        .child(
            row()
                .w_full()
                .mt(16.)
                .center_y()
                .gap(8.)
                .child(muted(format!("{} / {MAX_NAME}", name.chars().count())))
                .child(el().grow(1.))
                .child(
                    controls::button(t!("common-cancel"))
                        .on_press(|s: &mut Deck| s.sidebar.rename = None)
                        .build(k)
                        .clickable(),
                )
                .child(
                    controls::constrained(
                        controls::button(t!("common-rename"))
                            .variant(ButtonVariant::Contrast)
                            .on_press(finish),
                        k,
                        disabled,
                        t!("screens-name-invalid"),
                    )
                    .key("rename-save"),
                ),
        )
        .build(k, layer);
}
