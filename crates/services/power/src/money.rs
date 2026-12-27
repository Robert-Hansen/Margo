//! Currencies: how a price for one kWh and a sum are written.
use super::Zone;
use margo_platform::{decimal, t};

pub struct Money {
    pub code: &'static str,
    /// What stands beside a sum.
    pub sign: &'static str,
    /// The hundredth of it, where one kWh costs less than one.
    cent: Option<&'static str>,
    /// Decimals of the price of one kWh.
    digits: usize,
    /// The time zones where people pay with it, by the start of their names.
    zones: &'static [&'static str],
}

type Zones = &'static [&'static str];

const fn of(code: &'static str, sign: &'static str, zones: Zones) -> Money {
    Money {
        code,
        sign,
        cent: None,
        digits: 2,
        zones,
    }
}

/// One kWh costs a part of one.
const fn cents(code: &'static str, sign: &'static str, cent: &'static str, zones: Zones) -> Money {
    Money {
        cent: Some(cent),
        digits: 1,
        ..of(code, sign, zones)
    }
}

/// One kWh costs tens of these.
const fn small(code: &'static str, sign: &'static str, zones: Zones) -> Money {
    Money {
        digits: 1,
        ..of(code, sign, zones)
    }
}

/// With their code where the sign is not known everywhere or many fonts lack it.
#[rustfmt::skip]
pub const MONEY: &[Money] = &[
    of("DKK", "kr", &["Europe/Copenhagen", "Atlantic/Faroe", "America/Nuuk"]),
    of("NOK", "kr", &["Europe/Oslo", "Arctic/Longyearbyen"]),
    of("SEK", "kr", &["Europe/Stockholm"]),
    small("ISK", "kr", &["Atlantic/Reykjavik"]),
    cents("GBP", "£", "p", &["Europe/London", "Europe/Jersey", "Europe/Guernsey", "Europe/Isle_of_Man"]),
    cents("CHF", "CHF", "Rp.", &["Europe/Zurich", "Europe/Vaduz"]),
    of("CZK", "Kč", &["Europe/Prague"]),
    small("HUF", "Ft", &["Europe/Budapest"]),
    of("PLN", "zł", &["Europe/Warsaw"]),
    of("RON", "lei", &["Europe/Bucharest"]),
    small("RSD", "RSD", &["Europe/Belgrade"]),
    of("MKD", "MKD", &["Europe/Skopje"]),
    of("BAM", "KM", &["Europe/Sarajevo"]),
    of("ALL", "ALL", &["Europe/Tirane"]),
    of("MDL", "MDL", &["Europe/Chisinau"]),
    of("UAH", "UAH", &["Europe/Kyiv", "Europe/Kiev"]),
    of("TRY", "TL", &["Europe/Istanbul"]),
    cents("EUR", "€", "ct", &[
        "Europe/Amsterdam", "Europe/Andorra", "Europe/Athens", "Europe/Berlin", "Europe/Bratislava",
        "Europe/Brussels", "Europe/Dublin", "Europe/Helsinki", "Europe/Lisbon", "Europe/Ljubljana",
        "Europe/Luxembourg", "Europe/Madrid", "Europe/Malta", "Europe/Mariehamn", "Europe/Monaco",
        "Europe/Paris", "Europe/Podgorica", "Europe/Riga", "Europe/Rome", "Europe/San_Marino",
        "Europe/Sofia", "Europe/Tallinn", "Europe/Vatican", "Europe/Vienna", "Europe/Vilnius",
        "Europe/Zagreb", "Asia/Nicosia", "Atlantic/Azores", "Atlantic/Madeira", "Atlantic/Canary",
        "Africa/Ceuta", "Indian/Reunion", "America/Martinique", "America/Guadeloupe",
        "America/Cayenne",
    ]),
    cents("USD", "$", "¢", &[
        "America/New_York", "America/Chicago", "America/Denver", "America/Los_Angeles",
        "America/Phoenix", "America/Anchorage", "America/Detroit", "America/Boise",
        "America/Indiana/", "America/Kentucky/", "America/North_Dakota/", "America/Juneau",
        "America/Sitka", "America/Nome", "America/Puerto_Rico", "Pacific/Honolulu", "Pacific/Guam",
    ]),
    cents("CAD", "$", "¢", &[
        "America/Toronto", "America/Vancouver", "America/Edmonton", "America/Winnipeg",
        "America/Halifax", "America/St_Johns", "America/Regina", "America/Moncton",
        "America/Glace_Bay", "America/Goose_Bay", "America/Whitehorse", "America/Iqaluit",
    ]),
    cents("AUD", "$", "¢", &["Australia/"]),
    cents("NZD", "$", "¢", &["Pacific/Auckland", "Pacific/Chatham"]),
    of("MXN", "MXN", &[
        "America/Mexico_City", "America/Monterrey", "America/Tijuana", "America/Cancun",
        "America/Merida", "America/Chihuahua", "America/Hermosillo", "America/Mazatlan",
    ]),
    of("BRL", "R$", &[
        "America/Sao_Paulo", "America/Bahia", "America/Fortaleza", "America/Recife",
        "America/Manaus", "America/Belem", "America/Cuiaba", "America/Campo_Grande",
        "America/Maceio", "America/Araguaina", "America/Porto_Velho",
    ]),
    small("ARS", "ARS", &["America/Argentina/"]),
    small("CLP", "CLP", &["America/Santiago", "America/Punta_Arenas"]),
    small("COP", "COP", &["America/Bogota"]),
    of("PEN", "PEN", &["America/Lima"]),
    small("JPY", "JPY", &["Asia/Tokyo"]),
    small("KRW", "KRW", &["Asia/Seoul"]),
    of("CNY", "CNY", &["Asia/Shanghai", "Asia/Urumqi"]),
    of("HKD", "HKD", &["Asia/Hong_Kong"]),
    of("TWD", "TWD", &["Asia/Taipei"]),
    of("INR", "INR", &["Asia/Kolkata", "Asia/Calcutta"]),
    of("SGD", "SGD", &["Asia/Singapore"]),
    of("MYR", "MYR", &["Asia/Kuala_Lumpur", "Asia/Kuching"]),
    of("THB", "THB", &["Asia/Bangkok"]),
    small("IDR", "IDR", &["Asia/Jakarta", "Asia/Makassar", "Asia/Jayapura", "Asia/Pontianak"]),
    of("PHP", "PHP", &["Asia/Manila"]),
    small("VND", "VND", &["Asia/Ho_Chi_Minh"]),
    of("ILS", "ILS", &["Asia/Jerusalem"]),
    of("AED", "AED", &["Asia/Dubai"]),
    of("SAR", "SAR", &["Asia/Riyadh"]),
    of("ZAR", "R", &["Africa/Johannesburg"]),
    of("EGP", "EGP", &["Africa/Cairo"]),
    of("MAD", "MAD", &["Africa/Casablanca"]),
    small("NGN", "NGN", &["Africa/Lagos"]),
    small("KES", "KES", &["Africa/Nairobi"]),
];

/// Until somebody chooses one.
pub const NONE: Money = of("", "", &[]);

pub fn money(code: &str) -> Option<&'static Money> {
    MONEY.iter().find(|m| m.code == code)
}

/// With a real minus, and none before a zero.
fn number(value: f64, digits: usize) -> String {
    let text = decimal(value, digits);
    match text.strip_prefix('-') {
        Some(rest) if rest.contains(|c: char| ('1'..='9').contains(&c)) => format!("−{rest}"),
        Some(zero) => zero.into(),
        None => text,
    }
}

impl Money {
    /// What people pay with there, where Margo knows it.
    pub fn at(zone: Zone) -> Option<&'static Self> {
        let name = zone?.name();
        let fits = |m: &&Self| m.zones.iter().any(|z| name.starts_with(z));
        MONEY.iter().find(fits)
    }

    /// How many units of a price make one of the currency.
    pub fn parts(&self) -> f64 {
        if self.cent.is_some() { 100. } else { 1. }
    }

    /// The unit of a price, such as ct or kr.
    pub fn unit(&self) -> &'static str {
        self.cent.unwrap_or(self.sign)
    }

    /// The price of one kWh, without its unit.
    pub fn price(&self, value: f64) -> String {
        number(value * self.parts(), self.digits)
    }

    pub fn price_unit(&self, value: f64) -> String {
        let text = format!("{} {}", self.price(value), self.unit());
        text.trim_end().into()
    }

    fn sum_digits(&self, value: f64) -> usize {
        match value.abs() {
            _ if self.cent.is_none() && self.digits == 1 => 0,
            ..1. => 2,
            1. ..10. => 1,
            _ => 0,
        }
    }

    /// Such as 2.3 kr or £0.35.
    pub fn sum(&self, value: f64) -> String {
        let amount = number(value, self.sum_digits(value));
        if self.cent.is_some() && self.sign.chars().count() == 1 {
            t!("power-sign", sign = self.sign, amount = amount)
        } else {
            format!("{amount} {}", self.sign).trim_end().into()
        }
    }

    /// Whether so little is not worth talking about.
    pub fn nothing(&self, value: f64) -> bool {
        value < 1.5 * 0.1_f64.powi(self.sum_digits(value) as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_are_written_as_people_there_say_them() {
        let say = |code, value| money(code).unwrap().price_unit(value);
        assert_eq!(say("DKK", 2.9), "2.90 kr");
        assert_eq!(say("EUR", 0.2847), "28.5 ct");
        assert_eq!(say("GBP", 0.1602), "16.0 p");
        assert_eq!(say("HUF", 38.21), "38.2 Ft");
        assert_eq!(say("EUR", -0.0123), "−1.2 ct");
        assert_eq!(say("DKK", -0.001), "0.00 kr");
    }

    #[test]
    fn sums_have_no_more_digits_than_they_need() {
        let say = |code, value| money(code).unwrap().sum(value);
        assert_eq!(say("DKK", 2.31), "2.3 kr");
        assert_eq!(say("DKK", 41.7), "42 kr");
        assert_eq!(say("GBP", 0.352), "£0.35");
        assert_eq!(say("CHF", 0.352), "0.35 CHF");
        assert_eq!(say("HUF", 310.4), "310 Ft");
        let none = |code, value| money(code).unwrap().nothing(value);
        assert!(none("EUR", 0.01) && !none("EUR", 0.02));
        assert!(none("HUF", 1.) && !none("HUF", 30.) && none("DKK", -1.));
    }

    #[test]
    fn the_place_has_a_currency() {
        let at = |zone: &str| Money::at(zone.parse().ok()).map(|m| m.code);
        for (zone, code) in [
            ("Europe/Copenhagen", "DKK"),
            ("Europe/Berlin", "EUR"),
            ("America/New_York", "USD"),
            ("America/Toronto", "CAD"),
            ("Australia/Perth", "AUD"),
            ("Asia/Tokyo", "JPY"),
        ] {
            assert_eq!(at(zone), Some(code), "{zone}")
        }
        // Better none than a wrong one.
        assert_eq!(at("Asia/Kathmandu"), None);
        assert!(Money::at(None).is_none());
    }

    #[test]
    fn every_zone_is_a_real_one() {
        for start in MONEY.iter().flat_map(|m| m.zones) {
            let known = jiff_tzdb::available().any(|z| z.starts_with(start));
            assert!(known, "{start}")
        }
    }
}
