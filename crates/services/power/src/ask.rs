//! Asks the services.
use super::{Area, Place, Slot, Source, read};
use chrono::{Days, NaiveDate};
use margo_platform::telemetry;

/// The tariff of Octopus that has its own prices for each half hour.
const AGILE: &str = "AGILE-24-10-01";

pub enum Ask {
    /// Which time zone the place is in. This also says which country.
    Zone(Place),
    Prices {
        area: &'static Area,
        /// There, by its own clock.
        today: NaiveDate,
        /// Whether there may be prices for tomorrow.
        tomorrow: bool,
    },
}

pub enum Answer {
    Zone(Place, Option<String>),
    Prices(&'static Area, Option<Vec<Slot>>),
}

fn get(url: &str) -> Option<String> {
    telemetry::fetch(&margo_version::agent(), &["-f"], url)
}

fn zone((_, lat, lon): &Place) -> Option<String> {
    let at = format!("latitude={lat}&longitude={lon}");
    let url = format!("https://api.open-meteo.com/v1/forecast?{at}&timezone=auto&forecast_days=1");
    read::zone(&get(&url)?)
}

/// Norway and Sweden have one file for each day.
fn files(site: &str, area: &Area, days: &[NaiveDate]) -> Option<Vec<Slot>> {
    let mut all = Vec::new();
    for day in days {
        let day = day.format("%Y/%m-%d");
        let url = format!("https://www.{site}/api/v1/prices/{day}_{}.json", area.code);
        match get(&url).and_then(|text| read::nordic(&text, area.currency)) {
            Some(more) => all.extend(more),
            None if all.is_empty() => return None,
            // Tomorrow may not be there yet.
            None => break,
        }
    }
    Some(all)
}

fn charts(area: &Area, today: NaiveDate, end: NaiveDate) -> Option<Vec<Slot>> {
    let rate = if area.currency == "EUR" {
        1.
    } else {
        let currency = area.currency;
        let url = format!("https://api.frankfurter.dev/v2/rates?base=EUR&quotes={currency}");
        read::rate(&get(&url)?, currency)?
    };
    let code = area.code.replace('(', "%28").replace(')', "%29");
    let url = format!("https://api.energy-charts.info/price?bzn={code}&start={today}&end={end}");
    read::charts(&get(&url)?, rate)
}

fn energinet(code: &str, today: NaiveDate) -> Option<Vec<Slot>> {
    let filter = format!("%7B%22PriceArea%22:%5B%22{code}%22%5D%7D");
    let columns = "TimeUTC,DayAheadPriceDKK";
    let url = format!(
        "https://api.energidataservice.dk/dataset/DayAheadPrices?start={today}T00:00&sort=TimeUTC&limit=0&columns={columns}&filter={filter}"
    );
    read::energinet(&get(&url)?)
}

fn octopus(code: &str, today: NaiveDate) -> Option<Vec<Slot>> {
    let tariff = format!("{AGILE}/electricity-tariffs/E-1R-{AGILE}-{code}");
    let url = format!(
        "https://api.octopus.energy/v1/products/{tariff}/standard-unit-rates/?period_from={today}T00:00Z&page_size=200"
    );
    read::octopus(&get(&url)?)
}

fn prices(area: &Area, today: NaiveDate, tomorrow: bool) -> Option<Vec<Slot>> {
    let both = [today, today + Days::new(1)];
    let days = if tomorrow { &both[..] } else { &both[..1] };
    match area.source {
        Source::Energinet => energinet(area.code, today),
        Source::HvaKoster => files("hvakosterstrommen.no", area, days),
        Source::Elpriset => files("elprisetjustnu.se", area, days),
        Source::Octopus => octopus(area.code, today),
        Source::EnergyCharts { .. } => charts(area, today, both[1]),
    }
}

/// Takes seconds, so it runs beside the windows.
pub fn ask(ask: Ask) -> Answer {
    match ask {
        Ask::Zone(place) => {
            let zone = zone(&place);
            Answer::Zone(place, zone)
        }
        Ask::Prices {
            area,
            today,
            tomorrow,
        } => Answer::Prices(area, prices(area, today, tomorrow)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{area, local};

    #[test]
    #[ignore = "Asks the public price services"]
    fn every_service_answers() {
        let copenhagen = ("Copenhagen".to_owned(), 55.6759, 12.5655);
        assert_eq!(zone(&copenhagen).as_deref(), Some("Europe/Copenhagen"));
        let now = chrono::Utc::now().timestamp();
        // Energy-Charts allows two questions a minute.
        for id in ["DK2", "NO1", "SE3", "GB-C", "DE", "CZ"] {
            let area = area(id).unwrap();
            let today = local(now, area.zone()).date();
            let all = prices(area, today, false).unwrap();
            println!("{id} {} {:?}", all.len(), all[0]);
            assert!(all.iter().any(|s| s.at <= now && s.until > now), "{id}");
            assert!(all.windows(2).all(|w| w[0].until <= w[1].at), "{id}");
        }
    }
}
