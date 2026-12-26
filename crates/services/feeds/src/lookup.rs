use super::*;
use serde_json::Value;
use std::sync::mpsc;

pub type Results = Vec<(String, String)>;

#[derive(Default)]
pub struct Lookup {
    pub menu: rune_kit::ComboboxState,
    pub query: String,
    pub changed: Option<Instant>,
    pub pending: Option<mpsc::Receiver<Option<Results>>>,
    pub results: Results,
    pub failed: bool,
    pub city: bool,
}

impl Lookup {
    pub fn close(&mut self) {
        *self = Self::default()
    }

    pub fn change(&mut self, q: &str, city: bool) {
        self.query = q.trim().chars().take(80).collect();
        self.city = city;
        self.results.clear();
        self.failed = false;
        self.pending = None;
        self.changed = (!self.query.is_empty()).then(Instant::now);
    }

    pub fn poll(&mut self, tx: &mut Tx) -> bool {
        if let Some(t) = self.changed {
            if t.elapsed() < Duration::from_millis(320) {
                tx.wake_after(Duration::from_millis(50));
                return false;
            }
            self.changed = None;
            let (send, recv) = mpsc::channel();
            self.pending = Some(recv);
            let q = self.query.clone();
            let city = self.city;
            std::thread::spawn(move || {
                let _ = send.send(search(&q, city));
            });
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    tx.wake_after(Duration::from_millis(60));
                    return false;
                }
                result => {
                    self.pending = None;
                    let result = result.ok().flatten();
                    self.failed = result.is_none();
                    self.results = result.unwrap_or_default();
                    return true;
                }
            }
        }
        false
    }
}

pub fn search(query: &str, city: bool) -> Option<Results> {
    let (param, base) = if city {
        (
            "name",
            "https://geocoding-api.open-meteo.com/v1/search?count=12",
        )
    } else {
        (
            "q",
            "https://query1.finance.yahoo.com/v1/finance/search?quotesCount=12&newsCount=0",
        )
    };
    let json = telemetry::run(
        "curl.exe",
        &[
            "-q",
            "-fsS",
            "-A",
            "Margo/1.0",
            "--max-time",
            "8",
            "--max-filesize",
            "1048576",
            "--get",
            "--data-urlencode",
            &format!("{param}={query}"),
            base,
        ],
    )?;
    let data: Value = serde_json::from_str(&json).ok()?;
    let rows = data[if city { "results" } else { "quotes" }].as_array();
    let mut list = vec![];
    for item in rows.into_iter().flatten() {
        if city {
            let Some(name) = item["name"].as_str() else {
                continue;
            };
            let region = item["admin1"].as_str().unwrap_or("");
            let country = item["country"].as_str().unwrap_or("");
            let id = serde_json::to_string(&(
                name,
                item["latitude"].as_f64()?,
                item["longitude"].as_f64()?,
            ))
            .ok()?;
            list.push((id, format!("{name}  ·  {region}  ·  {country}")))
        } else {
            let Some(symbol) = item["symbol"].as_str() else {
                continue;
            };
            if !matches!(item["quoteType"].as_str(), Some("EQUITY" | "ETF" | "INDEX"))
                || !work::valid_symbol(symbol)
            {
                continue;
            }
            let name = item["longname"]
                .as_str()
                .or_else(|| item["shortname"].as_str())
                .unwrap_or("");
            let exchange = item["exchDisp"].as_str().unwrap_or("");
            list.push((symbol.into(), format!("{symbol}  ·  {exchange}  ·  {name}")))
        }
    }
    Some(list)
}

#[cfg(test)]
mod tests {

    #[test]
    #[ignore = "Uses public search services"]
    fn search_services() {
        let stocks = super::search("microsoft", false).unwrap();
        assert!(stocks.iter().any(|v| v.0 == "MSFT"));
        let cities = super::search("London", true).unwrap();
        assert_ne!(
            cities,
            [] as [(std::string::String, std::string::String); 0]
        );
    }
}
