//! A made-up home, for pictures and tests.
use super::*;

impl House {
    pub fn sample() -> Self {
        let mut home = Self::default();
        home.receive(&json!({
            "rooms": ["Living room", "Hall", "Kitchen", "Bathroom"],
            "scenes": [
                {"id":"scene.morning","name":"Good morning"},
                {"id":"scene.movie","name":"Movie"},
                {"id":"scene.night","name":"Good night"},
                {"id":"scene.leaving","name":"Leaving"},
            ],
            "things": [
                {"id":"climate.living","name":"Heating","room":"Living room","sort":"heat",
                    "state":"heat","doing":"idle","now":21.3,"goal":21.5,"low":7,"high":30,
                    "step":0.5,"can":["warm","on","off"]},
                {"id":"lock.front","name":"Front door","room":"Hall","sort":"lock",
                    "state":"locked","can":["lock","unlock"]},
                {"id":"cover.blinds","name":"Blinds","room":"Living room","sort":"cover",
                    "class":"blind","state":"open","level":50,"can":["open","stop","close"]},
                {"id":"cover.garage","name":"Garage","room":null,"sort":"cover",
                    "class":"garage","state":"closed","can":["open","close"]},
                {"id":"light.floor","name":"Floor lamp","room":"Living room","sort":"light",
                    "state":"on","can":["on","off"]},
                {"id":"light.table","name":"Dining table","room":"Kitchen","sort":"light",
                    "state":"off","can":["on","off"]},
                {"id":"switch.coffee","name":"Coffee","room":"Kitchen","sort":"plug",
                    "state":"off","can":["on","off"]},
                {"id":"vacuum.robot","name":"Vacuum","room":"Hall","sort":"vacuum",
                    "state":"docked","can":["start","dock"]},
                {"id":"sensor.bath","name":"Damp","room":"Bathroom","sort":"sensor",
                    "class":"humidity","state":"58","now":58,"unit":"%"},
                {"id":"sensor.window","name":"Window","room":"Kitchen","sort":"sensor",
                    "class":"window","state":"off"},
                {"id":"sensor.leak","name":"Washing machine","room":"Bathroom","sort":"sensor",
                    "class":"moisture","state":"off"},
            ],
        }));
        home
    }
}
