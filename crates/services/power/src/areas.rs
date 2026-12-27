//! Where prices are published for each hour, and by whom. One country can have several areas
//! with prices of their own.
use super::{Place, Zone};
use margo_platform::{id, language};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Energinet,
    HvaKoster,
    Elpriset,
    /// The Agile tariff, which has tax and transport in it.
    Octopus,
    EnergyCharts {
        /// Published under CC BY 4.0. The others may only be used privately.
        free: bool,
    },
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Energinet => "Energinet",
            Self::HvaKoster => "hvakosterstrommen.no",
            Self::Elpriset => "elprisetjustnu.se",
            Self::Octopus => "Octopus Agile",
            Self::EnergyCharts { .. } => "Energy-Charts.info",
        }
    }

    /// From this hour on, there can be prices for tomorrow.
    pub fn ready(self) -> u32 {
        if self == Self::Octopus { 16 } else { 13 }
    }
}

#[derive(PartialEq, Debug)]
pub struct Area {
    /// What the settings keep.
    pub id: &'static str,
    /// What the service calls it.
    pub code: &'static str,
    pub source: Source,
    pub currency: &'static str,
    country: &'static str,
    /// Its name within the country, with a town, unless it is all of it.
    part: &'static str,
    /// The time zones of the country. The first is the clock of the area.
    zones: &'static [&'static str],
    /// Latitude and longitude of towns. A place belongs to the area with the nearest one.
    towns: &'static [(f64, f64)],
}

/// A country, or a part of it, whose prices come from Energy-Charts.
const fn charts(
    id: &'static str,
    country: &'static str,
    zones: &'static [&'static str],
    free: bool,
) -> Area {
    Area {
        id,
        code: id,
        source: Source::EnergyCharts { free },
        currency: "EUR",
        country,
        part: "",
        zones,
        towns: &[],
    }
}

type Towns = &'static [(f64, f64)];

const fn danish(id: &'static str, part: &'static str, towns: Towns) -> Area {
    Area {
        source: Source::Energinet,
        currency: "DKK",
        part,
        towns,
        ..charts(id, id!("power-in-dk"), &["Europe/Copenhagen"], true)
    }
}

const fn norwegian(id: &'static str, part: &'static str, towns: Towns) -> Area {
    Area {
        source: Source::HvaKoster,
        currency: "NOK",
        part,
        towns,
        ..charts(id, id!("power-in-no"), &["Europe/Oslo"], true)
    }
}

const fn swedish(id: &'static str, part: &'static str, towns: Towns) -> Area {
    Area {
        source: Source::Elpriset,
        currency: "SEK",
        part,
        towns,
        ..charts(id, id!("power-in-se"), &["Europe/Stockholm"], true)
    }
}

/// `code` is the letter of the region in the names of tariffs.
const fn british(id: &'static str, code: &'static str, part: &'static str, towns: Towns) -> Area {
    Area {
        code,
        source: Source::Octopus,
        currency: "GBP",
        part,
        towns,
        ..charts(id, id!("power-in-gb"), &["Europe/London"], true)
    }
}

const fn italian(id: &'static str, part: &'static str, free: bool, towns: Towns) -> Area {
    Area {
        part,
        towns,
        ..charts(id, id!("power-in-it"), &["Europe/Rome"], free)
    }
}

const fn paid(currency: &'static str, area: Area) -> Area {
    Area { currency, ..area }
}

const fn called(code: &'static str, area: Area) -> Area {
    Area { code, ..area }
}

#[rustfmt::skip]
pub const AREAS: &[Area] = &[
    danish("DK1", "DK1 Aarhus", &[
        (56.16, 10.20), (57.05, 9.92), (55.47, 8.45), (55.40, 10.39), (54.94, 10.71), (56.71, 11.52), (54.91, 9.79), (55.31, 10.79),
    ]),
    danish("DK2", "DK2 København", &[
        (55.68, 12.57), (55.68, 11.09), (55.33, 11.14), (54.83, 11.14), (54.77, 11.87), (55.10, 14.71),
    ]),
    norwegian("NO1", "NO1 Oslo", &[(59.91, 10.75), (60.79, 11.07), (61.12, 10.47), (59.21, 10.93), (59.74, 10.20)]),
    norwegian("NO2", "NO2 Kristiansand", &[(58.15, 8.00), (58.97, 5.73), (59.41, 5.27), (59.21, 9.61), (59.56, 8.23)]),
    norwegian("NO3", "NO3 Trondheim", &[(63.43, 10.39), (62.47, 6.15), (62.74, 7.16), (61.45, 5.86), (62.07, 9.12), (64.47, 11.50)]),
    norwegian("NO4", "NO4 Tromsø", &[(69.65, 18.96), (67.28, 14.40), (66.31, 14.14), (69.97, 23.27), (69.73, 30.05)]),
    norwegian("NO5", "NO5 Bergen", &[(60.39, 5.32), (60.63, 6.42), (61.23, 7.10), (60.53, 8.21)]),
    swedish("SE1", "SE1 Luleå", &[(65.58, 22.15), (67.86, 20.23), (64.75, 20.95), (65.59, 19.17)]),
    swedish("SE2", "SE2 Sundsvall", &[(62.39, 17.31), (63.18, 14.64), (63.83, 20.26), (61.30, 17.06), (62.03, 14.35), (64.60, 16.68)]),
    swedish("SE3", "SE3 Stockholm", &[
        (59.33, 18.07), (57.71, 11.97), (60.67, 17.14), (59.38, 13.50), (61.01, 14.54), (57.78, 14.16), (57.63, 18.29), (57.11, 12.25), (57.76, 16.64),
    ]),
    swedish("SE4", "SE4 Malmö", &[(55.60, 13.00), (56.67, 12.86), (56.88, 14.81), (56.66, 16.36), (56.16, 15.59)]),
    british("GB-A", "A", "Norwich", &[(52.63, 1.30), (52.20, 0.12), (51.89, 0.90), (51.88, -0.42)]),
    british("GB-B", "B", "Nottingham", &[(52.95, -1.15), (52.64, -1.13), (53.23, -0.54), (52.41, -1.51), (52.24, -0.90)]),
    british("GB-C", "C", "London", &[(51.51, -0.12)]),
    british("GB-D", "D", "Liverpool", &[(53.41, -2.98), (53.19, -2.89), (53.23, -4.13), (52.41, -4.08)]),
    british("GB-E", "E", "Birmingham", &[(52.48, -1.90), (53.00, -2.18), (52.19, -2.22), (51.86, -2.24)]),
    british("GB-F", "F", "Newcastle", &[(54.98, -1.61), (54.57, -1.23), (53.96, -1.08)]),
    british("GB-G", "G", "Manchester", &[(53.48, -2.24), (53.76, -2.70), (54.89, -2.93), (54.05, -2.80)]),
    british("GB-H", "H", "Southampton", &[(50.90, -1.40), (51.75, -1.26), (51.45, -0.97), (50.72, -1.88), (51.56, -1.78)]),
    british("GB-J", "J", "Brighton", &[(50.82, -0.14), (51.28, 1.08), (51.24, -0.57), (51.27, 0.52)]),
    british("GB-K", "K", "Cardiff", &[(51.48, -3.18), (51.62, -3.94), (51.80, -4.97)]),
    british("GB-L", "L", "Exeter", &[(50.72, -3.53), (51.45, -2.59), (50.37, -4.14), (50.26, -5.05)]),
    british("GB-M", "M", "Leeds", &[(53.80, -1.55), (53.38, -1.47), (53.74, -0.33), (53.57, -0.08)]),
    british("GB-N", "N", "Glasgow", &[(55.86, -4.25), (55.95, -3.19), (55.07, -3.61), (54.90, -5.03), (55.77, -2.00)]),
    british("GB-P", "P", "Inverness", &[(57.48, -4.22), (57.15, -2.09), (56.46, -2.97), (58.98, -2.96), (60.15, -1.15), (56.41, -5.47), (58.21, -6.39), (55.43, -5.61)]),
    paid("GBP", called("IE(SEM)", Area {
        towns: &[(54.60, -5.93), (55.00, -7.31), (54.34, -7.64), (55.13, -6.66)],
        ..charts("NI", id!("power-in-ni"), &["Europe/London"], false)
    })),
    charts("AT", id!("power-in-at"), &["Europe/Vienna"], true),
    charts("BE", id!("power-in-be"), &["Europe/Brussels"], true),
    charts("BG", id!("power-in-bg"), &["Europe/Sofia"], false),
    paid("CHF", charts("CH", id!("power-in-ch"), &["Europe/Zurich", "Europe/Vaduz"], true)),
    charts("HR", id!("power-in-hr"), &["Europe/Zagreb"], false),
    paid("CZK", charts("CZ", id!("power-in-cz"), &["Europe/Prague"], true)),
    charts("EE", id!("power-in-ee"), &["Europe/Tallinn"], false),
    charts("FI", id!("power-in-fi"), &["Europe/Helsinki"], false),
    charts("FR", id!("power-in-fr"), &["Europe/Paris"], true),
    called("DE-LU", charts("DE", id!("power-in-de"), &["Europe/Berlin", "Europe/Busingen"], true)),
    charts("GR", id!("power-in-gr"), &["Europe/Athens"], false),
    paid("HUF", charts("HU", id!("power-in-hu"), &["Europe/Budapest"], true)),
    called("IE(SEM)", charts("IE", id!("power-in-ie"), &["Europe/Dublin"], false)),
    italian("IT-North", "Milano", true, &[
        (45.46, 9.19), (45.07, 7.69), (45.44, 12.33), (44.49, 11.34), (44.41, 8.93), (44.10, 9.82), (44.06, 12.57), (45.65, 13.77), (46.50, 11.35),
    ]),
    italian("IT-Centre-North", "Firenze", false, &[(43.77, 11.25), (43.62, 13.52), (43.55, 10.31), (44.03, 10.14), (42.76, 11.11)]),
    italian("IT-Centre-South", "Roma", false, &[(41.90, 12.50), (40.85, 14.27), (42.46, 14.21), (43.11, 12.39), (40.68, 14.77)]),
    italian("IT-South", "Bari", false, &[(41.12, 16.87), (40.64, 15.80), (41.56, 14.66), (40.35, 18.17), (41.46, 15.54)]),
    italian("IT-Calabria", "Reggio Calabria", false, &[(38.11, 15.65), (39.30, 16.25), (38.91, 16.59), (39.08, 17.13)]),
    italian("IT-Sicily", "Palermo", false, &[(38.12, 13.36), (37.50, 15.09), (38.19, 15.55), (36.93, 14.72)]),
    italian("IT-Sardinia", "Cagliari", false, &[(39.22, 9.12), (40.73, 8.56), (40.92, 9.50)]),
    charts("LV", id!("power-in-lv"), &["Europe/Riga"], false),
    charts("LT", id!("power-in-lt"), &["Europe/Vilnius"], false),
    called("DE-LU", charts("LU", id!("power-in-lu"), &["Europe/Luxembourg"], true)),
    charts("ME", id!("power-in-me"), &["Europe/Podgorica"], false),
    charts("NL", id!("power-in-nl"), &["Europe/Amsterdam"], true),
    paid("PLN", charts("PL", id!("power-in-pl"), &["Europe/Warsaw"], true)),
    charts("PT", id!("power-in-pt"), &["Europe/Lisbon"], false),
    paid("RON", charts("RO", id!("power-in-ro"), &["Europe/Bucharest"], false)),
    paid("RSD", charts("RS", id!("power-in-rs"), &["Europe/Belgrade"], false)),
    charts("SK", id!("power-in-sk"), &["Europe/Bratislava"], false),
    charts("SI", id!("power-in-si"), &["Europe/Ljubljana"], true),
    charts("ES", id!("power-in-es"), &["Europe/Madrid", "Atlantic/Canary", "Africa/Ceuta"], false),
];

pub fn area(id: &str) -> Option<&'static Area> {
    AREAS.iter().find(|a| a.id == id)
}

/// Roughly how far apart two places are, in degrees of latitude.
fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    let across = (a.1 - b.1) * a.0.to_radians().cos();
    across.hypot(a.0 - b.0)
}

impl Area {
    pub fn name(&self) -> String {
        let country = language::text(self.country);
        if self.part.is_empty() {
            country.into()
        } else {
            format!("{country} · {}", self.part)
        }
    }

    pub fn zone(&self) -> Zone {
        self.zones[0].parse().ok()
    }

    /// The area of a place whose time zone is known.
    pub fn of(place: &Place, zone: &str) -> Option<&'static Self> {
        let at = (place.1, place.2);
        // Corsica has no part in the market of France.
        if zone == "Europe/Paris" && at.0 < 43.1 && at.1 > 8.4 {
            return None;
        }
        let near = |a: &Self| {
            let all = a.towns.iter().map(|town| far(at, *town));
            all.fold(f64::MAX, f64::min)
        };
        let here = AREAS.iter().filter(|a| a.zones.contains(&zone));
        here.min_by(|a, b| near(a).total_cmp(&near(b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::money;

    fn of(lat: f64, lon: f64, zone: &str) -> Option<&'static str> {
        Area::of(&(String::new(), lat, lon), zone).map(|a| a.id)
    }

    #[test]
    fn a_place_belongs_to_one_area() {
        let copenhagen = "Europe/Copenhagen";
        for (lat, lon, zone, id) in [
            (55.68, 12.57, copenhagen, "DK2"),
            // On both sides of the Great Belt, and the island in the Baltic.
            (55.45, 10.66, copenhagen, "DK1"),
            (55.33, 11.14, copenhagen, "DK2"),
            (55.06, 14.92, copenhagen, "DK2"),
            (59.27, 18.10, "Europe/Stockholm", "SE3"),
            (55.70, 13.19, "Europe/Stockholm", "SE4"),
            (58.85, 5.74, "Europe/Oslo", "NO2"),
            (51.38, -2.36, "Europe/London", "GB-L"),
            (54.66, -5.67, "Europe/London", "NI"),
            (54.84, -5.12, "Europe/London", "GB-N"),
            (45.44, 10.99, "Europe/Rome", "IT-North"),
            (37.08, 15.29, "Europe/Rome", "IT-Sicily"),
            (48.14, 11.58, "Europe/Berlin", "DE"),
            (28.12, -15.43, "Atlantic/Canary", "ES"),
        ] {
            assert_eq!(of(lat, lon, zone), Some(id), "{lat} {lon}")
        }
    }

    #[test]
    fn nobody_publishes_prices_there() {
        assert_eq!(of(40.71, -74.01, "America/New_York"), None);
        assert_eq!(of(41.93, 8.74, "Europe/Paris"), None);
        assert_eq!(of(64.15, -21.94, "Atlantic/Reykjavik"), None);
    }

    #[test]
    fn every_area_is_complete() {
        for (i, a) in AREAS.iter().enumerate() {
            assert!(
                a.zone().is_some() && money(a.currency).is_some(),
                "{}",
                a.id
            );
            assert!(AREAS[..i].iter().all(|b| b.id != a.id), "{}", a.id);
            // Two areas on one clock are told apart by their towns.
            let alone = AREAS.iter().filter(|b| b.zones[0] == a.zones[0]).count() == 1;
            assert_eq!(alone, a.towns.is_empty(), "{}", a.id);
        }
    }
}
