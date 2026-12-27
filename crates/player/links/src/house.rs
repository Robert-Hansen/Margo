//! Everything else that Home Assistant looks after: heating, locks, blinds, scenes and sensors.
//! It comes from the same answer as the lights, so it costs no further requests.
use serde_json::{Value, json};
use std::collections::HashMap;

/// More would not be found on a display.
const THINGS: usize = 120;
const SCENES: usize = 24;

/// Names the room of each thing. Only administrators may ask for it.
pub const ROOMS: &str = "[{% for a in areas() %}[{{ area_name(a) | to_json }}, \
    {{ area_entities(a) | list | to_json }}]{% if not loop.last %},{% endif %}{% endfor %}]";

/// The names of the rooms in their order, and in which one each thing is.
#[derive(Default)]
pub struct Rooms {
    names: Vec<String>,
    of: HashMap<String, usize>,
}

impl Rooms {
    pub fn read(all: &Value) -> Self {
        let mut rooms = Self::default();
        for room in all.as_array().into_iter().flatten() {
            let Some(name) = room[0].as_str() else {
                continue;
            };
            let ids = room[1].as_array().into_iter().flatten();
            for id in ids.filter_map(Value::as_str) {
                rooms.of.insert(id.into(), rooms.names.len());
            }
            rooms.names.push(name.into())
        }
        rooms
    }
}

/// The kinds of things in their order on the display.
const SORTS: [&str; 8] = [
    "heat", "lock", "cover", "light", "plug", "fan", "vacuum", "sensor",
];

fn sort(domain: &str, class: &str) -> Option<&'static str> {
    let measures = matches!(class, "temperature" | "humidity" | "carbon_dioxide");
    let warns = matches!(
        class,
        "door" | "window" | "garage_door" | "opening" | "moisture" | "smoke" | "gas"
    );
    Some(match domain {
        "climate" => "heat",
        "lock" => "lock",
        "cover" => "cover",
        "light" => "light",
        "switch" | "input_boolean" => "plug",
        "fan" => "fan",
        "vacuum" => "vacuum",
        "sensor" if measures => "sensor",
        "binary_sensor" if warns => "sensor",
        _ => return None,
    })
}

/// What can be done with it.
fn can(sort: &str, a: &Value) -> Vec<&'static str> {
    let has = |bit: u64| a["supported_features"].as_u64().unwrap_or_default() & bit != 0;
    let some = |all: &[(bool, &'static str)]| -> Vec<_> {
        all.iter().filter(|o| o.0).map(|o| o.1).collect()
    };
    match sort {
        "heat" => some(&[
            (has(1) && a["temperature"].is_number(), "warm"),
            (has(256), "on"),
            (has(128), "off"),
        ]),
        // There is no place to type a code.
        "lock" if a["code_format"].is_string() => Vec::new(),
        "lock" => vec!["lock", "unlock"],
        "cover" => some(&[(has(1), "open"), (has(8), "stop"), (has(2), "close")]),
        "vacuum" => some(&[(has(8192), "start"), (has(16), "dock")]),
        "sensor" => Vec::new(),
        _ => vec!["on", "off"],
    }
}

fn thing(v: &Value, rooms: &Rooms) -> Option<Value> {
    let id = v["entity_id"].as_str()?;
    let a = &v["attributes"];
    let class = a["device_class"].as_str().unwrap_or_default();
    let sort = sort(id.split_once('.')?.0, class)?;
    let state = v["state"].as_str()?;
    // Somebody may count on these, so they stay and say that they do not answer.
    let gone = matches!(state, "unavailable" | "unknown");
    let matters = matches!(sort, "heat" | "lock" | "cover");
    let room = rooms.of.get(id).map(|i| &rooms.names[*i]);
    // Many computers and plugs tell how warm they are inside. They stand in no room.
    let inside = sort == "sensor" && room.is_none() && !rooms.names.is_empty();
    if gone && !matters || inside {
        return None;
    }
    let now = if id.starts_with("sensor.") {
        json!(state.parse::<f64>().ok()?)
    } else {
        a["current_temperature"].clone()
    };
    Some(json!({
        "id": id,
        "name": a["friendly_name"].as_str().unwrap_or(id),
        "room": room,
        "sort": sort,
        "class": class,
        "state": if gone { "gone" } else { state },
        "doing": a["hvac_action"],
        "now": now,
        "unit": a["unit_of_measurement"],
        "goal": a["temperature"],
        "low": a["min_temp"],
        "high": a["max_temp"],
        "step": a["target_temp_step"],
        "level": a["current_position"],
        "code": sort == "lock" && a["code_format"].is_string(),
        "can": if gone { Vec::new() } else { can(sort, a) },
    }))
}

/// What the app shows of all states.
pub fn read(states: &Value, rooms: &Rooms) -> Value {
    let all = || states.as_array().into_iter().flatten();
    let name = |v: &Value| v["name"].as_str().unwrap_or_default().to_lowercase();
    let mut things: Vec<_> = all().filter_map(|v| thing(v, rooms)).collect();
    things.sort_by_cached_key(|v| (SORTS.iter().position(|s| v["sort"] == *s), name(v)));
    things.truncate(THINGS);
    let scene = |v: &Value| {
        let id = v["entity_id"].as_str()?;
        let known = id.starts_with("scene.") && v["state"] != "unavailable";
        let name = v["attributes"]["friendly_name"].as_str().unwrap_or(id);
        known.then(|| json!({"id":id,"name":name}))
    };
    let mut scenes: Vec<_> = all().filter_map(scene).collect();
    scenes.sort_by_cached_key(name);
    scenes.truncate(SCENES);
    json!({"rooms":rooms.names,"things":things,"scenes":scenes})
}

/// The service of Home Assistant that does something, and what it needs to know. Nothing else
/// can be asked for.
pub fn call(id: &str, act: &str, value: Option<f64>) -> Option<(String, Value)> {
    let (domain, name) = id.split_once('.')?;
    let good = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
    if name.is_empty() || !name.bytes().all(good) {
        return None;
    }
    let service = match (domain, act) {
        ("light" | "switch" | "input_boolean" | "fan" | "climate" | "scene", "on") => "turn_on",
        ("light" | "switch" | "input_boolean" | "fan" | "climate", "off") => "turn_off",
        ("climate", "warm") => "set_temperature",
        ("lock", "lock") => "lock",
        ("lock", "unlock") => "unlock",
        ("cover", "open") => "open_cover",
        ("cover", "close") => "close_cover",
        ("cover", "stop") => "stop_cover",
        ("vacuum", "start") => "start",
        ("vacuum", "dock") => "return_to_base",
        _ => return None,
    };
    let mut body = json!({"entity_id":id});
    if act == "warm" {
        body["temperature"] = json!(value.filter(|v| v.is_finite())?)
    }
    Some((format!("{domain}/{service}"), body))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = include_str!("../fixtures/home.json");

    fn rooms() -> Rooms {
        Rooms::read(&json!([
            ["Living room", ["climate.living", "cover.blind"]],
            ["Bathroom", ["sensor.bath", "sensor.odd"]],
        ]))
    }

    fn home(rooms: &Rooms) -> Value {
        read(&serde_json::from_str(HOME).unwrap(), rooms)
    }

    #[test]
    fn a_home_in_its_order() {
        let v = home(&rooms());
        let things = v["things"].as_array().unwrap();
        let ids: Vec<_> = things.iter().map(|t| t["id"].as_str().unwrap()).collect();
        let expected = [
            "climate.gone",
            "climate.living",
            "lock.front",
            "lock.safe",
            "cover.blind",
            "sensor.bath",
        ];
        assert_eq!(ids, expected);
        assert_eq!(things[0]["state"], "gone");
        assert_eq!(things[0]["can"], json!([]));
        assert_eq!(things[1]["can"], json!(["warm", "on", "off"]));
        assert_eq!(things[1]["room"], "Living room");
        assert_eq!(things[2]["can"], json!(["lock", "unlock"]));
        assert_eq!(things[3]["can"], json!([]));
        assert_eq!(things[3]["code"], true);
        assert_eq!(things[5]["now"], 58.4);
        assert_eq!(v["scenes"], json!([{"id":"scene.movie","name":"Movie"}]));
        assert_eq!(v["rooms"], json!(["Living room", "Bathroom"]));
    }

    #[test]
    fn without_rooms_every_sensor_counts() {
        let v = home(&Rooms::default());
        let things = v["things"].as_array().unwrap();
        assert!(things.iter().any(|t| t["id"] == "sensor.cpu"));
        assert!(things.iter().all(|t| t["room"].is_null()));
        // Whoever is no administrator gets words instead of a list.
        let refused = json!({"message":"Unauthorized"});
        assert!(Rooms::read(&refused).names.is_empty());
    }

    #[test]
    fn only_what_the_widget_has_can_be_done() {
        let (path, body) = call("climate.living", "warm", Some(22.)).unwrap();
        assert_eq!(path, "climate/set_temperature");
        let expected = json!({"entity_id":"climate.living","temperature":22.});
        assert_eq!(body, expected);
        assert_eq!(call("lock.front", "unlock", None).unwrap().0, "lock/unlock");
        for (id, act) in [
            ("lock.front", "open"),
            ("scene.movie", "off"),
            ("climate.living", "warm"),
            ("script.x", "on"),
            ("all", "on"),
            ("lock.", "unlock"),
            ("lock.a/../b", "unlock"),
        ] {
            assert!(call(id, act, None).is_none(), "{id} {act}");
        }
    }
}
