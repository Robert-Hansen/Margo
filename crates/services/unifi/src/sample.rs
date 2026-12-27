//! A made-up home, for the library, the documents and the tests.
use super::*;
use std::sync::OnceLock;

/// The size of the drawn pictures.
const W: u32 = 320;
const H: u32 = 180;

/// A drawing in place of what a camera sees.
struct Paint(Vec<u8>);

impl Paint {
    fn new(top: u32, bottom: u32) -> Self {
        let mut all = Vec::with_capacity((W * H * 4) as usize);
        for y in 0..H {
            for _ in 0..W {
                for shift in [16, 8, 0] {
                    let part = |c: u32| c >> shift & 0xFF;
                    all.push(((part(top) * (H - y) + part(bottom) * y) / H) as u8)
                }
                all.push(255)
            }
        }
        Self(all)
    }

    fn dots(&mut self, c: u32, inside: impl Fn(i32, i32) -> bool) {
        for (i, dot) in self.0.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let i = i as u32;
            if inside((i % W) as i32, (i / W) as i32) {
                let [_, r, g, b] = c.to_be_bytes();
                dot.copy_from_slice(&[r, g, b, 255])
            }
        }
    }

    fn rect(&mut self, [x, y, w, h]: [i32; 4], c: u32) {
        self.dots(c, |a, b| (x..x + w).contains(&a) && (y..y + h).contains(&b))
    }

    fn round(&mut self, [x, y, rx, ry]: [i32; 4], c: u32) {
        self.dots(c, |a, b| {
            let (dx, dy) = ((a - x) * ry, (b - y) * rx);
            dx * dx + dy * dy <= rx * rx * ry * ry
        })
    }

    fn done(self) -> rune::Pixels {
        rune::Pixels::from_rgba(W, H, self.0)
    }
}

fn driveway() -> Paint {
    let mut p = Paint::new(0x22304A, 0x1A2436);
    p.round([276, 26, 12, 12], 0xE8EAD8);
    p.dots(0x4A5162, |x, y| y > 96 && (x - 170).abs() < y - 30);
    p.rect([14, 54, 96, 66], 0x5C4A42);
    p.dots(0x3A2E2C, |x, y| {
        y < 54 && y > 14 && (x - 62).abs() < (y - 14) * 3 / 2
    });
    p.rect([34, 76, 56, 44], 0x9A8C78);
    p.rect([196, 122, 72, 24], 0xAA4A10);
    p.rect([210, 104, 42, 20], 0xB8CFE8);
    for x in [212, 252] {
        p.round([x, 148, 9, 9], 0x14161C)
    }
    p
}

fn door() -> Paint {
    let mut p = Paint::new(0x5A4C46, 0x4C403C);
    p.rect([0, 150, 320, 30], 0x3A3230);
    p.rect([176, 12, 88, 140], 0x24504A);
    p.rect([190, 26, 60, 42], 0xFFD88A);
    p.round([252, 88, 5, 5], 0xFFD88A);
    p.round([40, 98, 24, 28], 0x44803F);
    p.rect([28, 122, 24, 28], 0xB0541C);
    p
}

fn garden() -> Paint {
    let mut p = Paint::new(0x3A5F72, 0x2A4A58);
    p.rect([0, 62, 320, 30], 0x7A5A40);
    p.rect([0, 92, 320, 88], 0x2F5F38);
    p.round([140, 138, 62, 18], 0x5A9AC4);
    p.rect([238, 80, 12, 44], 0x553A2C);
    p.round([244, 56, 38, 38], 0x44803F);
    p
}

fn garage() -> Paint {
    let mut p = Paint::new(0x3C424E, 0x343A46);
    p.rect([0, 140, 320, 40], 0x545C68);
    p.rect([18, 22, 110, 76], 0x7A5A40);
    for y in [44, 70] {
        p.rect([18, y, 110, 4], 0x3A2E2C)
    }
    p.rect([28, 28, 26, 16], 0x1E60C0);
    p.rect([64, 54, 30, 16], 0xB0541C);
    for x in [198, 268] {
        p.round([x, 136, 24, 24], 0xC8D0DA);
        p.round([x, 136, 19, 19], 0x3A404C)
    }
    p.rect([196, 104, 62, 5], 0x7EE2A8);
    p
}

/// The front door while somebody brings a parcel.
fn visitor() -> Paint {
    let mut p = door();
    p.round([88, 70, 26, 28], 0xDCA27C);
    p.dots(0x1E60C0, |x, y| {
        let (dx, dy) = (x - 88, y - 58);
        dy < 0 && dx * dx + dy * dy < 28 * 28
    });
    p.round([88, 150, 52, 52], 0x1E60C0);
    p.rect([44, 124, 88, 56], 0xB88A58);
    p.rect([84, 124, 8, 56], 0x8A6238);
    p
}

fn stills() -> HashMap<String, rune::Pixels> {
    static ALL: OnceLock<HashMap<String, rune::Pixels>> = OnceLock::new();
    ALL.get_or_init(|| {
        let all = [
            ("driveway", driveway()),
            ("front", door()),
            ("garden", garden()),
            ("garage", garage()),
            ("ring-1", visitor()),
            ("ring-2", door()),
            ("ring-3", visitor()),
        ];
        let done = all.map(|(id, p)| (id.to_owned(), p.done()));
        done.into()
    })
    .clone()
}

impl Unifi {
    pub fn sample() -> Self {
        let now = now();
        let ago = |minutes: i64| Some(now - minutes * 60);
        let gear = |id: &str, name: &str, kind: &str| Gear {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            ports: kind == "switch",
            ..Default::default()
        };
        let mut garden = gear("garden", "Garden", "wifi");
        garden.state = State::Offline;
        garden.seen = ago(20);
        let client = |name: &str, at: &str, wifi: bool, minutes: i64| Client {
            mac: format!("02:{name}"),
            name: name.into(),
            wifi,
            at: Some(at.into()),
            ip: format!("192.168.1.{}", 20 + minutes % 90),
            since: ago(minutes),
        };
        let mut clients = vec![
            client("Phone of Ida", "upstairs", true, 95),
            client("Living room TV", "living", true, 1_300),
            client("Desk computer", "switch", false, 300),
            client("Phone of Noah", "living", true, 190),
            client("Driveway camera", "switch", false, 9_000),
            client("Printer", "switch", false, 9_000),
            client("Speaker", "living", true, 4_000),
            client("Tablet", "upstairs", true, 40),
        ];
        let known = clients.iter().map(|c| c.mac.clone()).collect();
        clients.push(Client {
            mac: "02:new".into(),
            name: String::new(),
            wifi: true,
            at: Some("living".into()),
            ip: "192.168.1.87".into(),
            since: ago(2),
        });
        let talk = |(name, down, up, used, at): (&str, f32, f32, u64, Option<u64>)| {
            let wifi = if name == "Tablet" {
                "Margo Guests"
            } else {
                "Margo Home"
            };
            let talk = Talk {
                mac: format!("02:{name}"),
                down: Some(down),
                up: Some(up),
                used: Some(used * 1_000_000),
                wifi: if at.is_none() {
                    wifi.into()
                } else {
                    String::new()
                },
                net: "Default".into(),
                at: at.map(|_| "switch".into()),
                port: at,
                signal: at.is_none().then_some(-58.),
                me: name == "Desk computer",
                gone: None,
            };
            (talk.mac.clone(), talk)
        };
        let talks: HashMap<_, _> = [
            ("Living room TV", 81., 3., 4_200, None),
            ("Desk computer", 38., 4., 18_600, Some(2)),
            ("Driveway camera", 0.4, 11., 96_400, Some(5)),
            ("Phone of Ida", 7., 1., 640, None),
            ("Phone of Noah", 2., 0.4, 310, None),
            ("Tablet", 1., 0.2, 85, None),
            ("Speaker", 0.3, 0., 1_900, None),
            ("Printer", 0., 0., 12, Some(6)),
            ("new", 0.2, 0.1, 4, None),
        ]
        .map(talk)
        .into();
        let trail_of = |t: &Talk| {
            let (down, up) = (t.down.unwrap_or(0.), t.up.unwrap_or(0.));
            let shift = t.mac.len() as f32;
            let point = |i: i64| {
                let i = i as f32 + shift * 3.;
                let wave = 0.75 + (i * 0.37).sin() * 0.25 + (i * 0.11).sin() * 0.3;
                (
                    now / 60 * 60 - (59 - (i - shift * 3.) as i64) * 60,
                    down * wave,
                    up * wave,
                )
            };
            (t.mac.clone(), (0..60).map(point).collect())
        };
        let traffic = Traffic {
            trails: talks.values().map(trail_of).collect(),
            talks: Some(talks),
            uplinks: vec![Uplink {
                at: "switch".into(),
                port: 3,
                name: "Living room".into(),
            }],
            blocked: Some(vec![Blocked {
                mac: "02:Old laptop".into(),
                name: "Old laptop".into(),
                until: None,
            }]),
            ..Default::default()
        };
        let port = |(number, speed, power): (u64, u64, bool)| Port {
            number,
            up: speed > 0,
            speed: (speed > 0).then_some(speed),
            poe: number > 2,
            power,
        };
        let ports = [
            (1, 10_000, false),
            (2, 1_000, false),
            (3, 2_500, true),
            (4, 0, false),
            (5, 1_000, true),
            (6, 1_000, true),
            (7, 0, false),
            (8, 0, false),
        ];
        let names = [(1, "Gateway"), (2, "Desk computer"), (5, "Driveway camera")];
        let names = names.map(|(n, name)| (port_key("switch", n), name.to_owned()));
        let person = |phone: &str, name: &str, home: bool, minutes: i64| Person {
            mac: format!("02:{phone}"),
            name: name.into(),
            home,
            at: ago(minutes),
        };
        let camera = |id: &str, name: &str, light: Option<&str>| Camera {
            id: id.into(),
            name: name.into(),
            online: true,
            bell: id == "front",
            light: light.map(Into::into),
            lit: false,
        };
        let sensor = |id: &str, name: &str, kind: &str, battery: f32| Sensor {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            online: true,
            battery: Some(battery),
            ..Default::default()
        };
        let ring = |id: &str, minutes: i64| Ring {
            id: id.into(),
            camera: "front".into(),
            at: now - minutes * 60,
            seen: true,
        };
        let met = |name: &str, minutes: i64| Met {
            name: name.into(),
            wifi: true,
            at: now - minutes * 60,
        };
        let wave = |i: i64| {
            let slow = (i as f32 * 0.37).sin() * 42. + (i as f32 * 0.91).sin() * 30.;
            (300. + i as f32 * 1.6 + slow).round()
        };
        let trail = (0..60).map(|i| {
            let up = 30. + (i as f32 * 0.7).sin() * 7.;
            ((now / 60 - 59 + i) * 60, wave(i), up.round())
        });
        Self {
            state: "ready".into(),
            console: Console {
                address: "https://192.168.1.1".into(),
                network: true,
                protect: true,
            },
            flow: Some(Flow {
                down: 412.,
                up: 38.,
                peak: 431.,
                since: ago(23 * 1_440 + 200),
                trail: trail.collect(),
                out: None,
            }),
            gear: Some(vec![
                gear("gateway", "Gateway", "gateway"),
                gear("switch", "Office switch", "switch"),
                gear("living", "Living room", "wifi"),
                gear("upstairs", "Upstairs", "wifi"),
                garden,
            ]),
            clients: Some(clients),
            traffic,
            ports: [("switch".to_owned(), ports.map(port).to_vec())].into(),
            one: One {
                id: "living".into(),
                since: ago(48 * 1_440 + 60),
                cpu: Some(18.),
                memory: Some(52.),
            },
            wifi: Some(Wifi {
                names: vec!["Margo Home".into(), "Margo Guests".into()],
                name: "Margo Guests".into(),
                secret: Some("welcome-to-our-home".into()),
                open: false,
                hidden: false,
                portal: true,
            }),
            code: Some(Code {
                code: "4821390557".into(),
                minutes: 1_440,
                until: None,
            }),
            cameras: Some(vec![
                camera("driveway", "Driveway", Some("lamp-1")),
                camera("front", "Front door", Some("lamp-2")),
                camera("garden", "Garden", None),
                camera("garage", "Garage", None),
            ]),
            stills: stills(),
            sensors: vec![
                Sensor {
                    open: Some(true),
                    changed: ago(12),
                    ..sensor("garage", "Garage", "garage", 92.)
                },
                Sensor {
                    open: Some(false),
                    changed: ago(300),
                    ..sensor("front", "Front door", "door", 88.)
                },
                Sensor {
                    temperature: Some(-18.),
                    ..sensor("freezer", "Freezer", "none", 80.)
                },
                Sensor {
                    temperature: Some(19.5),
                    humidity: Some(41.),
                    ..sensor("bedroom", "Bedroom", "none", 76.)
                },
                Sensor {
                    humidity: Some(61.),
                    ..sensor("basement", "Basement", "leak", 95.)
                },
            ],
            sensed: true,
            rings: vec![
                ring("ring-1", 47),
                ring("ring-2", 320),
                ring("ring-3", 1_200),
            ],
            noticed: [("driveway".to_owned(), ("vehicle".to_owned(), now))].into(),
            kept: Kept {
                known: Some(known),
                met: vec![met("Living room TV", 1_300), met("Phone of Ida", 7_000)],
                people: vec![
                    person("Phone of Ida", "Ida", true, 95),
                    person("Phone of Noah", "Noah", true, 190),
                    person("Phone of Maja", "Maja", false, 610),
                    person("Phone of Otto", "Otto", false, 1_500),
                ],
                ports: names.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }
}
