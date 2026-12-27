//! Made-up moments, for pictures and tests.
use super::*;
use used::Service;

/// A kind of widget and its place.
type Place = (usize, [i32; 4]);

/// A home that is connected, with these widgets.
fn with(s: &mut Deck, t: Unifi, widgets: &[Place]) {
    let mut hub = links::Hub::default();
    hub.used.add(Service::Unifi);
    hub.loaded = true;
    hub.unifi = t;
    *s.links.lock().unwrap() = hub;
    let place = |(kind, [x, y, w, h]): &Place| layout::placed(*kind, *x, *y, *w, *h);
    s.layouts[0] = widgets.iter().map(place).collect();
    s.page = 0
}

fn touch(s: &Deck, i: usize, open: Open) {
    let id = s.layouts[0][i].id;
    s.links.lock().unwrap().unifi.open.insert(id, open);
}

const NETWORK: [Place; 5] = [
    (kinds::UNIFI_INTERNET, [0, 0, 13, 12]),
    (kinds::UNIFI_EQUIPMENT, [13, 0, 10, 12]),
    (kinds::UNIFI_NEW, [23, 0, 10, 12]),
    (kinds::UNIFI_GUEST, [33, 0, 15, 7]),
    (kinds::UNIFI_PORTS, [33, 7, 15, 5]),
];

const HOME: [Place; 4] = [
    (kinds::UNIFI_BELL, [0, 0, 17, 12]),
    (kinds::UNIFI_CAMERAS, [17, 0, 13, 12]),
    (kinds::UNIFI_HOME, [30, 0, 8, 12]),
    (kinds::UNIFI_ROOMS, [38, 0, 10, 12]),
];

/// The network while all is well.
pub fn network(s: &mut Deck) {
    with(s, Unifi::sample(), &NETWORK)
}

/// A console that answers and told nothing so far.
fn fresh() -> Unifi {
    let mut t = Unifi::default();
    t.state = "ready".into();
    t.console = Unifi::sample().console;
    t
}

/// The network until the console told about it.
pub fn network_soon(s: &mut Deck) {
    with(s, fresh(), &NETWORK)
}

/// Something is open and its own data is on the way.
pub fn open_soon(s: &mut Deck) {
    let mut t = Unifi::sample();
    t.clients = None;
    t.one = Default::default();
    t.stills.clear();
    let widgets = [
        (kinds::UNIFI_INTERNET, [0, 0, 11, 12]),
        (kinds::UNIFI_EQUIPMENT, [11, 0, 10, 12]),
        (kinds::UNIFI_NEW, [21, 0, 9, 12]),
        (kinds::UNIFI_CAMERAS, [30, 0, 10, 12]),
        (kinds::UNIFI_HOME, [40, 0, 8, 12]),
    ];
    with(s, t, &widgets);
    touch(s, 0, Open::Clients);
    touch(s, 1, Open::Gear("living".into()));
    touch(s, 4, Open::Person("02:Phone of Ida".into()))
}

/// Doors, cameras and people until the console told about them.
pub fn home_soon(s: &mut Deck) {
    let mut t = fresh();
    t.kept = Unifi::sample().kept;
    with(s, t, &HOME)
}

/// The smaller sizes until then.
pub fn small_soon(s: &mut Deck) {
    small(s);
    let mut t = fresh();
    t.kept = Unifi::sample().kept;
    s.links.lock().unwrap().unifi = t
}

/// The same after a finger opened something in each.
pub fn network_open(s: &mut Deck) {
    let t = Unifi::sample();
    let moment = t.flow.as_ref().map_or(0, |f| f.trail[34].0);
    with(s, t, &NETWORK);
    touch(s, 0, Open::Moment(moment));
    touch(s, 1, Open::Gear("living".into()));
    touch(s, 2, Open::Client("02:new".into()));
    touch(s, 3, Open::Times);
    touch(s, 4, Open::Port(5))
}

/// Every way that the list of devices looks: as a list, one of them open, and the smaller sizes.
pub fn devices(s: &mut Deck) {
    let sizes = [
        [0, 0, 14, 12],
        [14, 0, 10, 12],
        [24, 0, 8, 12],
        [32, 0, 8, 12],
        [40, 0, 8, 6],
        [40, 6, 8, 6],
    ];
    let places = sizes.map(|at| (kinds::UNIFI_DEVICES, at));
    with(s, Unifi::sample(), &places);
    let tv = || "02:Living room TV".to_owned();
    touch(s, 1, Open::Device(tv()));
    touch(s, 2, Open::Block(tv()));
    touch(s, 5, Open::Device(tv()))
}

/// A quiet night, when little goes in and out.
pub fn quiet(s: &mut Deck) {
    internet_sizes(s);
    let mut hub = s.links.lock().unwrap();
    hub.unifi.open.clear();
    if let Some(f) = &mut hub.unifi.flow {
        for v in [&mut f.down, &mut f.up, &mut f.peak] {
            *v /= 4_000.
        }
        for m in &mut f.trail {
            m.1 /= 4_000.;
            m.2 /= 4_000.
        }
    }
}

/// Ports with a computer that holds many others, one of them open.
pub fn homelab(s: &mut Deck) {
    let mut t = Unifi::sample();
    let names = [
        ("70:85:c0:00:00:00", "proxmox", 3.),
        ("bc:24:11:00:00:01", "jellyfin", 46.),
        ("bc:24:11:00:00:02", "nextcloud", 12.),
        ("bc:24:11:00:00:03", "home-assistant", 0.6),
        ("bc:24:11:00:00:04", "pihole", 0.2),
        ("bc:24:11:00:00:05", "postgres", 7.),
        ("bc:24:11:00:00:06", "grafana", 1.),
        ("bc:24:11:00:00:07", "nginx", 21.),
        ("bc:24:11:00:00:08", "gitea", 0.),
        ("bc:24:11:00:00:09", "immich", 4.),
    ];
    let clients = names.map(|(mac, name, _)| {
        json!({"mac":mac,"name":name,"at":"switch","since":now() - 700_000,"ip":"10.0.0.9"})
    });
    let talks = names.map(|(mac, _, down)| {
        json!({"mac":mac,"at":"switch","port":3,"net":"Homelab","down":down,"up":down / 4.,
            "used":9_000_000_000_u64})
    });
    t.receive(&json!({"clients":clients,"traffic":talks,"uplinks":[]}));
    // A server has its own power.
    for port in t.ports.values_mut().flatten() {
        port.power &= port.number != 3
    }
    let places = [
        [0, 0, 15, 12],
        [15, 0, 15, 12],
        [30, 0, 10, 12],
        [40, 0, 8, 6],
        [40, 6, 8, 5],
    ];
    with(s, t, &places.map(|at| (kinds::UNIFI_PORTS, at)));
    touch(s, 1, Open::Port(3));
    touch(s, 2, Open::Device("bc:24:11:00:00:01".into()));
    touch(s, 3, Open::Port(3))
}

/// A wide one, this computer, something blocked, and a console that tells less.
pub fn devices_more(s: &mut Deck) {
    let places = [
        [0, 0, 20, 6],
        [0, 6, 20, 6],
        [20, 0, 9, 12],
        [29, 0, 9, 12],
        [38, 0, 10, 6],
        [38, 6, 7, 4],
    ];
    let mut t = Unifi::sample();
    t.block("02:Tablet", "Tablet", Some(now() + 1_800));
    with(s, t, &places.map(|at| (kinds::UNIFI_DEVICES, at)));
    touch(s, 1, Open::Device("02:Phone of Ida".into()));
    touch(s, 2, Open::Device("02:Desk computer".into()));
    touch(s, 3, Open::Device("02:Tablet".into()));
    touch(s, 4, Open::Block("02:Speaker".into()))
}

/// Lists, and the picture for guests as large as it can be.
pub fn network_more(s: &mut Deck) {
    let widgets = [
        (kinds::UNIFI_INTERNET, [0, 0, 13, 12]),
        (kinds::UNIFI_EQUIPMENT, [13, 0, 10, 12]),
        (kinds::UNIFI_GUEST, [23, 0, 12, 12]),
        (kinds::UNIFI_GUEST, [35, 0, 13, 12]),
    ];
    with(s, Unifi::sample(), &widgets);
    touch(s, 0, Open::Clients);
    touch(s, 1, Open::Gear("garden".into()));
    touch(s, 3, Open::Large)
}

/// Nothing comes in, a device restarts and a port has no power.
pub fn trouble(s: &mut Deck) {
    let mut t = Unifi::sample();
    if let Some(flow) = &mut t.flow {
        flow.out = Some(now() - 360)
    }
    t.restart("living");
    t.cycle("switch", 5);
    let all = t.clients.iter().flatten();
    t.kept.known = Some(all.map(|c| c.mac.clone()).collect());
    with(s, t, &NETWORK);
    touch(s, 1, Open::Gear("living".into()));
    touch(s, 4, Open::Port(5))
}

/// Doors, cameras and people while all is quiet.
pub fn home(s: &mut Deck) {
    with(s, Unifi::sample(), &HOME)
}

/// The same after a finger opened something in each.
pub fn home_open(s: &mut Deck) {
    home(s);
    touch(s, 0, Open::Ring("ring-1".into()));
    touch(s, 1, Open::Camera("driveway".into()));
    touch(s, 2, Open::Person("02:Phone of Maja".into()));
    touch(s, 3, Open::Sensor("garage".into()))
}

fn rung() -> Unifi {
    let mut t = Unifi::sample();
    if let Some(r) = t.rings.first_mut() {
        r.at = now();
        r.seen = false
    }
    t
}

/// Somebody rings, and the basement is wet.
pub fn urgent(s: &mut Deck) {
    let mut t = rung();
    if let Some(r) = t.sensors.iter_mut().find(|r| r.id == "basement") {
        r.leak = Some(now() - 120)
    }
    with(s, t, &HOME)
}

/// Somebody rings while another screen is open.
pub fn ringing(s: &mut Deck) {
    with(s, rung(), &HOME);
    if s.layouts.len() < 2 {
        s.layouts.push(Vec::new())
    }
    s.page = 1
}

/// The smaller sizes.
pub fn small(s: &mut Deck) {
    let widgets = [
        (kinds::UNIFI_INTERNET, [0, 0, 7, 6]),
        (kinds::UNIFI_INTERNET, [7, 0, 7, 6]),
        (kinds::UNIFI_EQUIPMENT, [14, 0, 9, 6]),
        (kinds::UNIFI_NEW, [23, 0, 9, 5]),
        (kinds::UNIFI_GUEST, [32, 0, 10, 5]),
        (kinds::UNIFI_GUEST, [42, 0, 6, 5]),
        (kinds::UNIFI_BELL, [0, 6, 10, 6]),
        (kinds::UNIFI_CAMERAS, [10, 6, 8, 6]),
        (kinds::UNIFI_HOME, [18, 6, 11, 5]),
        (kinds::UNIFI_ROOMS, [29, 6, 10, 6]),
        (kinds::UNIFI_ROOMS, [39, 6, 9, 6]),
    ];
    with(s, Unifi::sample(), &widgets);
    touch(s, 1, Open::Counts);
    touch(s, 10, Open::Sensor("freezer".into()))
}

/// The internet from the smallest size on, one of them touched.
pub fn internet_sizes(s: &mut Deck) {
    let sizes = [
        [0, 0, 6, 4],
        [6, 0, 9, 4],
        [15, 0, 7, 5],
        [22, 0, 12, 6],
        [34, 0, 14, 4],
        [0, 6, 7, 6],
        [7, 6, 11, 6],
        [18, 6, 20, 6],
        [38, 6, 10, 6],
    ];
    with(
        s,
        Unifi::sample(),
        &sizes.map(|at| (kinds::UNIFI_INTERNET, at)),
    );
    let hub = s.links.lock().unwrap();
    let at = hub.unifi.flow.as_ref().map(|f| f.trail[36].0);
    drop(hub);
    touch(s, 1, Open::Moment(at.unwrap()));
    touch(s, 6, Open::Moment(at.unwrap()));
    touch(s, 8, Open::Clients)
}

fn select(s: &mut Deck, i: usize) {
    s.panel = 2;
    layout::select(s, i)
}

pub fn people_settings(s: &mut Deck) {
    home(s);
    select(s, 2)
}

pub fn port_settings(s: &mut Deck) {
    network(s);
    select(s, 4)
}

pub fn guest_settings(s: &mut Deck) {
    network(s);
    select(s, 3)
}
