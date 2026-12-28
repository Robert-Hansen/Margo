//! Whole visits to a made-up console on this computer.
use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::Mutex,
};
use tungstenite::{Message, WebSocket, handshake::derive_accept_key, protocol::Role};

/// What the console was asked: the method and address, and what came with it.
type Asked = (String, Value);
type Answer = fn(&str) -> (u16, Value);

const NETWORK: &str = "/proxy/network/integration/v1/";
const INNER: &str = "/proxy/network/api/s/";
const PROTECT: &str = "/proxy/protect/integration/v1/";
/// A picture with one dot.
const DOT: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x70, 0x68, 0x38, 0x00,
    0x00, 0x02, 0x84, 0x01, 0x81, 0x26, 0x97, 0xA7, 0x2B, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

/// Answers requests until nobody asks any more.
fn serve(answer: Answer) -> (String, Receiver<Asked>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", door.local_addr().unwrap());
    let (tx, asked) = channel();
    std::thread::spawn(move || {
        for stream in door.incoming().map_while(Result::ok) {
            let tx = tx.clone();
            std::thread::spawn(move || visit(stream, answer, &tx));
        }
    });
    (address, asked)
}

/// Goes on until the other side leaves, as a console does.
fn visit(stream: TcpStream, answer: Answer, asked: &Sender<Asked>) -> std::io::Result<()> {
    let mut from = BufReader::new(stream);
    while reply(&mut from, answer, asked)? {}
    Ok(())
}

fn reply(
    from: &mut BufReader<TcpStream>,
    answer: Answer,
    asked: &Sender<Asked>,
) -> std::io::Result<bool> {
    let mut first = String::new();
    if from.read_line(&mut first)? == 0 {
        return Ok(false);
    }
    let (mut length, mut key, mut socket) = (0, String::new(), String::new());
    loop {
        let mut line = String::new();
        from.read_line(&mut line)?;
        let Some((name, value)) = line.trim().split_once(':') else {
            break;
        };
        let value = value.trim();
        match name.to_lowercase().as_str() {
            "content-length" => length = value.parse().unwrap_or(0),
            "x-api-key" => value.clone_into(&mut key),
            "sec-websocket-key" => value.clone_into(&mut socket),
            _ => {}
        }
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body)?;
    let what = first.rsplit_once(' ').map_or("", |(what, _)| what);
    let what = what
        .replace(NETWORK, "")
        .replace(INNER, "inner/")
        .replace(PROTECT, "protect/");
    let sent = serde_json::from_slice(&body).unwrap_or_default();
    let _ = asked.send((what.clone(), sent));
    if !socket.is_empty() {
        ring(from, &socket)?;
        return Ok(false);
    }
    let (status, v) = if key == "good" {
        answer(&what)
    } else {
        (401, Value::Null)
    };
    let body = if what.contains("/snapshot") {
        DOT.to_vec()
    } else {
        v.to_string().into_bytes()
    };
    let to = from.get_mut();
    write!(
        to,
        "HTTP/1.1 {status} x\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )?;
    to.write_all(&body)?;
    Ok(true)
}

/// Somebody is at the door as soon as Margo listens.
fn ring(from: &mut BufReader<TcpStream>, key: &str) -> std::io::Result<()> {
    let accept = derive_accept_key(key.as_bytes());
    write!(
        from.get_mut(),
        "HTTP/1.1 101 x\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\
         Sec-WebSocket-Accept: {accept}\r\n\r\n"
    )?;
    let mut line = WebSocket::from_raw_socket(from.get_ref().try_clone()?, Role::Server, None);
    for item in [
        json!({"id":"m","type":"motion","device":"cam"}),
        json!({"id":"r","type":"ring","device":"cam","start":5_000}),
        json!({"id":"s","type":"smartDetectZone","device":"cam","smartDetectTypes":["person"]}),
    ] {
        let text = json!({"type":"add","item":item}).to_string();
        let _ = line.send(Message::text(text));
    }
    // Stays until the other side goes.
    while line.read().is_ok() {}
    Ok(())
}

/// A worker that talks to it, the way in, and what the app hears.
fn work(ways: Ways) -> (Door, Receiver<Value>) {
    let (tx, rx) = channel();
    let (out, told) = channel();
    let tell = Box::new(move |v| {
        let _ = out.send(v);
    });
    let mut worker = Worker::new(tx.clone(), ways, tell);
    std::thread::spawn(move || worker.run(&rx));
    (Door(tx), told)
}

/// Waits until the app hears something about a part.
fn hear(told: &Receiver<Value>, part: &str) -> Value {
    loop {
        let v = told.recv_timeout(Duration::from_secs(10)).expect(part);
        if let Some(v) = v["unifi"].get(part) {
            return v.clone();
        }
    }
}

fn asked(all: &Receiver<Asked>, what: &str) -> Asked {
    loop {
        let one = all.recv_timeout(Duration::from_secs(10)).expect(what);
        if one.0.contains(what) {
            return one;
        }
    }
}

const NOTHING: Store = Store {
    load: || Ok(None),
    save: |_| {},
    clear: || {},
};

/// The tests give the whole address, as the made-up console has no certificate.
const WAYS: Ways = Ways {
    store: NOTHING,
    address: |text| text.starts_with("http").then(|| text.to_owned()),
    reach: || false,
    flow: Duration::from_millis(300),
};

fn page(all: &Value) -> Value {
    json!({"offset":0,"limit":200,"totalCount":all.as_array().map_or(0, Vec::len),"data":all})
}

/// What this console knows.
fn answer(what: &str) -> (u16, Value) {
    let (what, _) = what.split_once('?').unwrap_or((what, ""));
    let v = match what {
        "GET sites" => page(&json!([{"id":"home","name":"Default",
            "internalReference":"main"}])),
        "GET sites/home/devices" => page(&json!([
            {"id":"gw","name":"Gateway","state":"ONLINE","features":["gateway"]},
            {"id":"sw","name":"Switch","state":"ONLINE","features":["switching"],
                "macAddress":"0A:00:00:00:00:01"},
            {"id":"ap","name":"Garden","state":"OFFLINE","features":["accessPoint"],
                "macAddress":"0A:00:00:00:00:02"}])),
        "GET sites/home/devices/gw/statistics/latest" => {
            json!({"uptimeSec":600,"uplink":{"rxRateBps":0,"txRateBps":0}})
        }
        "GET sites/home/devices/ap/statistics/latest" => {
            json!({"lastHeartbeatAt":"1970-01-02T00:00:00Z","cpuUtilizationPct":17.6})
        }
        "GET sites/home/devices/sw" => json!({"interfaces":{"ports":[
            {"idx":1,"state":"UP","speedMbps":1000,"poe":{"enabled":true,"state":"UP"}}]}}),
        "GET sites/home/clients" => page(&json!([{"type":"WIRED","macAddress":"AA","name":"Pc",
            "uplinkDeviceId":"sw"},{"type":"VPN","name":"Away"}])),
        "GET sites/home/wifi/broadcasts" => page(&json!([
            {"id":"1","name":"Home","enabled":true},
            {"id":"2","name":"Our guests","enabled":true,
                "hotspotConfiguration":{"type":"CAPTIVE_PORTAL"}}])),
        "GET sites/home/wifi/broadcasts/1" => {
            json!({"securityConfiguration":{"type":"WPA2_PERSONAL","passphrase":"private"}})
        }
        "GET sites/home/wifi/broadcasts/2" => {
            json!({"securityConfiguration":{"type":"WPA2_PERSONAL","passphrase":"welcome"}})
        }
        "GET sites/home/hotspot/vouchers" => page(&json!([])),
        "POST sites/home/hotspot/vouchers" => {
            let new = json!([{"name":"Margo","code":"123","timeLimitMinutes":60}]);
            return (201, json!({"vouchers":new}));
        }
        "POST sites/home/devices/sw/actions" => return (403, Value::Null),
        "GET inner/main/stat/sta" => json!({"data":[
            {"mac":"02:00:00:00:00:01","is_wired":true,"ip":"127.0.0.1","network":"Home",
                "sw_mac":"0a:00:00:00:00:01","sw_port":3,"last_seen":1_000,
                "wired-tx_bytes-r":1_000_000,"wired-rx_bytes-r":125_000,"wired-tx_bytes":5_000},
            {"mac":"02:00:00:00:00:02","is_wired":false,"essid":"Our WiFi","signal":-61,
                "ap_mac":"0a:00:00:00:00:02","tx_bytes":7,"rx_bytes":5,"last_seen":500}]}),
        "GET inner/main/stat/device" => json!({"data":[{"mac":"0a:00:00:00:00:02",
            "uplink":{"uplink_mac":"0a:00:00:00:00:01","uplink_remote_port":4}}]}),
        "GET inner/main/rest/user" => json!({"data":[
            {"mac":"02:00:00:00:00:02","blocked":false,"name":"Phone"},
            {"mac":"02:00:00:00:00:03","blocked":true,"hostname":"tablet"}]}),
        "POST inner/main/cmd/stamgr" => json!({"meta":{"rc":"ok"}}),
        "GET protect/meta/info" => json!({"applicationVersion":"7.3"}),
        "GET protect/cameras" => json!([{"id":"cam","name":"Door","state":"CONNECTED"}]),
        "GET protect/cameras/cam/snapshot" => Value::Null,
        "GET protect/lights" => json!([{"id":"lamp","camera":"cam","isLightOn":true}]),
        "GET protect/sensors" => json!([{"id":"s","name":"Garage","mountType":"garage",
            "isOpened":true,"stats":{}}]),
        _ if what.starts_with("POST") || what.starts_with("PATCH") => json!({}),
        _ => return (404, Value::Null),
    };
    (200, v)
}

/// Connects and waits until the console is ready.
fn enter(ways: Ways, answer: Answer, wants: &Value) -> (Door, Receiver<Value>, Receiver<Asked>) {
    let (web, all) = serve(answer);
    let (door, told) = work(ways);
    door.send(json!({"op":"connect","try":3,"host":web,"key":" good ","wants":wants}));
    assert_eq!(hear(&told, "console")["network"], true);
    assert_eq!(hear(&told, "state"), "ready");
    (door, told, all)
}

#[test]
fn a_wrong_address_or_key_is_said() {
    let (web, _all) = serve(answer);
    let (door, told) = work(WAYS);
    for (host, key, state) in [
        ("nowhere", "good", "address"),
        (web.as_str(), "", "refused"),
        (web.as_str(), "bad", "refused"),
    ] {
        door.send(json!({"op":"connect","try":1,"host":host,"key":key,"wants":{}}));
        assert_eq!(hear(&told, "state"), state, "{host} {key}");
    }
    // Nothing was kept, so there is nothing to open.
    door.send(json!({"op":"open","wants":{}}));
    assert_eq!(hear(&told, "state"), "refused");
}

#[test]
fn a_console_without_the_interface_is_old() {
    let (web, _all) = serve(|_| (404, Value::Null));
    let (door, told) = work(WAYS);
    door.send(json!({"op":"connect","try":1,"host":web,"key":"good","wants":{}}));
    assert_eq!(hear(&told, "state"), "old");
}

#[test]
fn a_console_that_is_away_is_tried_again() {
    let (web, _all) = serve(|_| (503, Value::Null));
    let (door, told) = work(WAYS);
    door.send(json!({"op":"connect","try":1,"host":web,"key":"good","wants":{}}));
    assert_eq!(hear(&told, "state"), "lost");
    // A button says that nothing happens, and shows what is.
    door.send(json!({"op":"restart","id":"ap"}));
    assert!(!hear(&told, "note").as_str().unwrap().is_empty());
    assert_eq!(hear(&told, "undo"), "ap");
}

#[test]
fn a_console_that_was_given_up_is_still_looked_for() {
    let (web, _all) = serve(|_| (503, Value::Null));
    let (tx, _rx) = channel();
    let mut worker = Worker::new(tx, WAYS, Box::new(|_| {}));
    worker.order(&json!({"op":"connect","host":web,"key":"good","wants":{}}));
    worker.tries = Tries::new(&[]);
    worker.work();
    assert!(worker.api.is_some() && worker.due.contains_key("enter"));
    // A refused key is not tried again.
    worker.failed(Why::Refused);
    assert!(worker.api.is_none() && worker.due.is_empty());
}

#[test]
fn a_store_that_does_not_open_is_no_refused_key() {
    let store = Store {
        load: || Err(()),
        ..NOTHING
    };
    let (door, told) = work(Ways { store, ..WAYS });
    door.send(json!({"op":"open","wants":{}}));
    assert_eq!(hear(&told, "state"), "locked");
}

#[test]
fn a_network_alone_is_enough() {
    let only = |what: &str| {
        if what.contains("protect") {
            (404, Value::Null)
        } else {
            answer(what)
        }
    };
    let (web, _all) = serve(only);
    let (door, told) = work(WAYS);
    let wants = json!({"cameras":true,"sensors":true,"clients":true});
    door.send(json!({"op":"connect","try":1,"host":web,"key":"good","wants":wants}));
    let console = hear(&told, "console");
    assert_eq!(console["network"], true);
    assert_eq!(console["protect"], false);
    assert_eq!(hear(&told, "clients").as_array().unwrap().len(), 1);
}

#[test]
fn only_what_is_shown_is_read() {
    let (door, told, all) = enter(WAYS, answer, &json!({"gear":true}));
    let gear = hear(&told, "gear");
    assert_eq!(gear[2]["state"], "offline");
    assert_eq!(gear[2]["seen"], 86_400);
    assert_eq!(hear(&told, "ports")["sw"][0]["speed"], 1000);
    let paths: Vec<_> = all.try_iter().map(|a| a.0).collect();
    for quiet in ["clients", "cameras", "sensors", "wifi", "subscribe"] {
        assert!(!paths.iter().any(|p| p.contains(quiet)), "{quiet}");
    }
    door.send(json!({"op":"wants","wants":{"one":"ap","sensors":true}}));
    assert_eq!(hear(&told, "one")["cpu"], 18.);
    assert_eq!(hear(&told, "sensors")[0]["open"], true);
}

#[test]
fn a_silent_internet_is_asked_twice() {
    let (_door, told, _all) = enter(WAYS, answer, &json!({"flow":true}));
    assert_eq!(hear(&told, "flow")["out"], Value::Null);
    // One more message comes where a minute begins between the two.
    assert!((0..3).any(|_| hear(&told, "flow")["out"].is_i64()));
}

#[test]
fn a_quiet_night_is_no_outage() {
    let ways = Ways {
        reach: || true,
        ..WAYS
    };
    let (_door, told, all) = enter(ways, answer, &json!({"flow":true}));
    assert_eq!(hear(&told, "flow")["out"], Value::Null);
    asked(&all, "gw/statistics");
    asked(&all, "gw/statistics");
    let later = told.recv_timeout(Duration::from_secs(1));
    assert!(later.is_err() || later.unwrap()["unifi"]["flow"]["out"].is_null());
}

#[test]
fn the_password_of_the_own_wifi_stays_away() {
    let (door, told, all) = enter(WAYS, answer, &json!({"wifi":""}));
    let wifi = hear(&told, "wifi");
    assert_eq!(wifi["name"], "Our guests");
    assert_eq!(wifi["secret"], "welcome");
    assert_eq!(wifi["portal"], true);
    assert_eq!(wifi["names"], json!(["Home", "Our guests"]));
    assert!(!all.try_iter().any(|a| a.0.contains("broadcasts/1")));
    // None of them was made here so far.
    assert_eq!(hear(&told, "code"), Value::Null);
    door.send(json!({"op":"code","minutes":60}));
    assert_eq!(hear(&told, "code")["code"], "123");
    assert_eq!(asked(&all, "POST").1["timeLimitMinutes"], 60);
}

#[test]
fn orders_reach_the_console() {
    let (door, told, all) = enter(WAYS, answer, &json!({}));
    door.send(json!({"op":"restart","id":"ap"}));
    let (what, body) = asked(&all, "POST");
    assert_eq!(what, "POST sites/home/devices/ap/actions");
    assert_eq!(body["action"], "RESTART");
    door.send(json!({"op":"power","id":"sw","port":5}));
    let (what, body) = asked(&all, "POST");
    assert_eq!(
        what,
        "POST sites/home/devices/sw/interfaces/ports/5/actions"
    );
    assert_eq!(body["action"], "POWER_CYCLE");
    door.send(json!({"op":"light","id":"lamp","on":false}));
    let (what, body) = asked(&all, "PATCH");
    assert_eq!(what, "PATCH protect/lights/lamp");
    assert_eq!(body["isLightForceEnabled"], false);
    // A refusal takes back what the app already showed, and so does an id that is none.
    for id in ["sw", "../sites"] {
        door.send(json!({"op":"restart","id":id}));
        assert!(!hear(&told, "note").as_str().unwrap().is_empty());
        assert_eq!(hear(&told, "undo"), id);
    }
}

#[test]
fn what_each_device_does_is_read() {
    let wants = json!({"traffic":true,"blocked":true,"ports":["sw"]});
    let (_door, told, _all) = enter(WAYS, answer, &wants);
    let all = hear(&told, "traffic");
    let [pc, phone] = [&all[0], &all[1]];
    assert_eq!((&pc["down"], &pc["up"]), (&json!(8.0), &json!(1.0)));
    assert_eq!((&pc["at"], &pc["port"]), (&json!("sw"), &json!(3)));
    assert_eq!((&pc["me"], &pc["gone"]), (&json!(true), &Value::Null));
    assert_eq!(
        (&phone["wifi"], &phone["at"]),
        (&json!("Our WiFi"), &json!("ap"))
    );
    assert_eq!((&phone["used"], &phone["down"]), (&json!(12), &Value::Null));
    // It is still listed, but was silent for long.
    assert!(phone["gone"].is_i64() && phone["me"] == false);
    let links = hear(&told, "uplinks");
    assert_eq!(links, json!([{"at":"sw","port":4,"name":"Garden"}]));
    let blocked = hear(&told, "blocked");
    assert_eq!(
        blocked,
        json!([{"mac":"02:00:00:00:00:03","name":"tablet"}])
    );
}

#[test]
fn without_the_inner_interface_the_rest_goes_on() {
    let only = |what: &str| {
        if what.contains("inner/") {
            (403, Value::Null)
        } else {
            answer(what)
        }
    };
    let wants = json!({"traffic":true,"blocked":true,"clients":true});
    let (door, told, _all) = enter(WAYS, only, &wants);
    assert_eq!(hear(&told, "clients").as_array().unwrap().len(), 1);
    assert!(
        hear(&told, "none")
            .as_array()
            .is_some_and(|a| a.contains(&json!("traffic")))
    );
    door.send(json!({"op":"wants","wants":{"one":"ap"}}));
    assert_eq!(hear(&told, "one")["cpu"], 18.);
}

#[test]
fn a_device_is_blocked_but_never_this_computer() {
    let (door, told, all) = enter(WAYS, answer, &json!({"traffic":true}));
    hear(&told, "traffic");
    let phone = "02:00:00:00:00:02";
    for (op, cmd) in [
        ("kick", "kick-sta"),
        ("block", "block-sta"),
        ("allow", "unblock-sta"),
    ] {
        door.send(json!({"op":op,"id":phone}));
        let (what, body) = asked(&all, "POST");
        assert_eq!(what, "POST inner/main/cmd/stamgr");
        assert_eq!(body, json!({"cmd":cmd,"mac":phone}));
    }
    for id in ["02:00:00:00:00:01", "phone"] {
        door.send(json!({"op":"block","id":id}));
        assert_eq!(hear(&told, "undo"), id);
    }
    assert!(!all.try_iter().any(|a| a.0.contains("POST")));
}

#[test]
fn a_ring_comes_with_a_picture() {
    let (_door, told, _all) = enter(
        WAYS,
        answer,
        &json!({"events":true,"cameras":true,"stills":["cam"]}),
    );
    let cameras = hear(&told, "cameras");
    assert_eq!(cameras[0]["light"], "lamp");
    assert_eq!(cameras[0]["lit"], true);
    let still = hear(&told, "still");
    let size = still["w"].as_u64().unwrap() * still["h"].as_u64().unwrap() * 8;
    assert_eq!(still["cover"].as_str().unwrap().len() as u64, size);
    let ring = hear(&told, "ring");
    assert_eq!(ring, json!({"id":"r","camera":"cam","at":5}));
    assert_eq!(hear(&told, "face")["id"], "r");
    assert_eq!(hear(&told, "saw")["what"], "person");
}

#[test]
fn the_app_need_not_wait_for_what_is_not_there() {
    fn bare(what: &str) -> (u16, Value) {
        match what.split('?').next().unwrap_or(what) {
            "GET sites/home/devices" => (
                200,
                page(
                    &json!([{"id":"sw","name":"Switch","model":"USW","state":"ONLINE",
                    "ipAddress":"10.0.0.2","features":["switching"]}]),
                ),
            ),
            "GET sites/home/clients" => (404, Value::Null),
            _ => answer(what),
        }
    }
    let wants = json!({"flow":true,"clients":true});
    let (_door, told, _all) = enter(WAYS, bare, &wants);
    assert_eq!(hear(&told, "none"), json!(["flow"]));
    assert_eq!(hear(&told, "none"), json!(["clients", "flow"]));
}

static KEPT: Mutex<Option<String>> = Mutex::new(None);

#[test]
fn a_key_is_kept_only_when_the_app_says_so() {
    let store = Store {
        load: || Ok(KEPT.lock().unwrap().clone()),
        save: |text| *KEPT.lock().unwrap() = Some(text.into()),
        clear: || *KEPT.lock().unwrap() = None,
    };
    let (door, told, _all) = enter(Ways { store, ..WAYS }, answer, &json!({}));
    assert!(KEPT.lock().unwrap().is_none());
    door.send(json!({"op":"keep"}));
    door.send(json!({"op":"close"}));
    door.send(json!({"op":"open","wants":{}}));
    assert_eq!(hear(&told, "state"), "ready");
    // Another address without a key takes the one that was kept.
    let kept: Value = serde_json::from_str(KEPT.lock().unwrap().as_ref().unwrap()).unwrap();
    door.send(json!({"op":"connect","try":9,"host":kept["base"],"key":"","wants":{}}));
    assert_eq!(hear(&told, "state"), "ready");
    door.send(json!({"op":"forget"}));
    door.send(json!({"op":"open","wants":{}}));
    assert_eq!(hear(&told, "state"), "refused");
    assert!(KEPT.lock().unwrap().is_none());
}

/// Whatever is due must be taken from the list, or the worker would never rest again.
#[test]
fn a_light_without_cameras_on_screen_does_not_keep_it_awake() {
    let (web, _all) = serve(answer);
    let (tx, _rx) = channel();
    let mut worker = Worker::new(tx, WAYS, Box::new(|_| {}));
    worker.order(&json!({"op":"connect","host":web,"key":" good ","wants":{}}));
    worker.work();
    assert!(worker.ready);
    worker.order(&json!({"op":"light","id":"lamp","on":true}));
    assert!(worker.due.is_empty(), "{:?}", worker.due);
    worker.order(&json!({"op":"light","id":"lamp","on":true,"wants":{"cameras":true}}));
    assert!(worker.due.contains_key("cameras"));
}
