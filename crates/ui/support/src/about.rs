use super::*;
use controls::setting;
use report::{button, link_button, press, show};
use rune_kit::ButtonVariant;

pub fn about_page(s: &Deck, w: f32, k: &Kit) -> El {
    let facts = support::facts(s);
    let build =
        margo_version::commit().map_or_else(|| t!("support-about-source").into(), String::from);
    let displays = col()
        .items_end()
        .gap(2.)
        .children(s.displays.iter().map(|d| muted(display(d))));
    let version = margo_version::current();
    let channel = if version.is_nightly() {
        t!("support-nightly")
    } else {
        t!("support-stable")
    };
    let copy = button(k, "about-copy", t!("support-about-copy")).on_press(|s: &mut Deck| {
        if clipboard::write(&support::facts(s).text()) {
            s.status = notices::done(t!("support-copied"));
        } else {
            s.status = notices::check(t!("clipboard-not-copied"));
        }
    });
    let unknown = t!("support-about-unknown");
    let found = |value: String| {
        muted(if value.is_empty() {
            unknown.to_owned()
        } else {
            value
        })
        .min_w(0.)
        .wrap()
    };
    let mut help = vec![setting(
        t!("support-about-problem"),
        t!("support-about-report-help"),
        button(k, "about-report", t!("support-report")).on_press(show),
    )];
    if let Some(address) = s.release.repository {
        let open = |key: &str, name: &str, path: &str| {
            link_button(k, key, name, format!("{address}{path}"))
        };
        help.push(setting(
            t!("support-about-project"),
            t!("support-about-license"),
            row()
                .flex_wrap()
                .gap(8.)
                .child(open(
                    "about-guide",
                    t!("support-about-guide"),
                    "/blob/HEAD/docs/README.md",
                ))
                .child(open("about-github", t!("support-about-github"), "")),
        ));
    }
    let credits = s.release.repository.map(|address| {
        let page = format!("{address}/blob/HEAD/docs/credits.md");
        link_button(k, "about-credits", t!("support-about-credits"), page)
    });
    let licenses = margo_version::NOTICES.map(|text| {
        button(k, "about-licenses", t!("support-about-licenses"))
            .on_press(move |s: &mut Deck| licenses::show(s, text))
    });
    if credits.is_some() || licenses.is_some() {
        help.push(setting(
            t!("support-about-made"),
            t!("support-about-made-help"),
            row()
                .flex_wrap()
                .gap(8.)
                .children(credits)
                .children(licenses),
        ));
    }
    let update = s
        .release
        .available()
        .filter(|_| !s.access.viewer)
        .map(|version| {
            press(
                k,
                "about-update",
                &t!("support-about-update", version = version.to_string()),
                ButtonVariant::Contrast,
            )
            .on_press(|s: &mut Deck| {
                s.finder.clear();
                s.panel = UPDATES;
            })
        });
    col()
        .w(w)
        .h_full()
        .min_h(0.)
        .gap(10.)
        .scroll(rune::ScrollSpec::default())
        .child(
            row()
                .w_full()
                .center_y()
                .gap(24.)
                .flex_wrap()
                .child(logo::mark_at(104.))
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(4.)
                        .child(
                            text("Margo")
                                .font(TextStyle::new(32., 700.))
                                .color(ui(0.98)),
                        )
                        .child(muted(t!("support-about-tagline")).w_full().wrap())
                        .child(
                            body(t!(
                                "support-about-version",
                                version = version.to_string(),
                                channel = channel
                            ))
                            .w_full()
                            .wrap(),
                        ),
                )
                .children(update),
        )
        .child(
            row()
                .w_full()
                .mt(14.)
                .center_y()
                .gap(8.)
                .child(controls::section(t!("support-about-this-computer")))
                .child(el().grow(1.))
                .child(finder::findable(
                    copy,
                    t!("support-about-this-computer"),
                    "",
                )),
        )
        .child(controls::group(
            w,
            vec![
                setting(t!("support-about-build"), "", found(build)),
                setting(t!("support-about-system"), "", found(facts.system)),
                setting(t!("support-about-graphics"), "", found(facts.graphics)),
                setting(t!("support-about-displays"), "", displays),
            ],
        ))
        .child(controls::section(t!("support-about-help")).mt(14.))
        .child(controls::group(w, help))
        .child(el().h(16.))
}

/// A display in the language of the page. The report has them in English.
fn display(d: &rune::Display) -> String {
    t!(
        "support-about-display",
        width = d.size.0,
        height = d.size.1,
        scale = (d.scale * 100.).round() as u32
    )
}
