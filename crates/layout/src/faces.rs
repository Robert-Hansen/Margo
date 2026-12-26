use crate::{kinds, t};

pub fn names(kind: usize) -> Option<Vec<&'static str>> {
    Some(match kind {
        kinds::WORLD_CLOCK => vec![t!("style-digital"), t!("style-analog"), t!("style-split")],
        kinds::PROGRESS | kinds::DRIVES | kinds::BATTERY => {
            vec![t!("style-bar"), t!("style-ring"), t!("style-segments")]
        }
        kinds::COUNTDOWN | kinds::UPTIME => {
            vec![t!("style-digital"), t!("style-tiles"), t!("style-stacked")]
        }
        kinds::DICE => vec![
            t!("style-engraved"),
            t!("style-pips"),
            t!("style-glass"),
            t!("style-pair"),
        ],
        kinds::COIN => vec![
            t!("style-sun-moon"),
            t!("style-two-metals"),
            t!("style-last-ten"),
            t!("style-whole-tile"),
        ],
        kinds::WATER => vec![
            t!("style-glasses"),
            t!("style-drop"),
            t!("style-whole-tile"),
            t!("style-one-glass"),
        ],
        kinds::NETWORK => vec![t!("style-stacked"), t!("style-columns"), t!("style-trends")],
        kinds::STOCK..=kinds::EXCHANGE
        | kinds::REPOSITORY..=kinds::RELEASES
        | kinds::NPM
        | kinds::DEADLINE => vec![
            t!("style-details"),
            t!("style-spotlight"),
            t!("style-inline"),
        ],
        _ => return None,
    })
}
