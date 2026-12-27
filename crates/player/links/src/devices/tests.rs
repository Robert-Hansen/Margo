use super::*;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::{
    io::{Read, Write},
    net::TcpListener,
};

#[test]
fn password_proof() {
    // Worked out with another program from the description of the protocol.
    let answer = "nAQPLeQ94q0Rp4BGVQZ53uulXLO5qZ8Vn2dUsIpQZWc=";
    assert_eq!(proof("pass", "salt", "word"), answer);
}

#[test]
fn studio_follows_obs() {
    let mut s = Studio::new("x".into());
    s.receive(&json!({"op":0,"d":{"authentication":{"salt":"a","challenge":"b"}}}));
    assert!(s.out[0]["d"]["authentication"].is_string());
    s.out.clear();
    s.receive(&json!({"op":2}));
    assert_eq!(s.out.len(), 4);
    let reply = |id: &str, data: Value| json!({"op":7,"d":{"requestId":id,"requestStatus":{"result":true},"responseData":data}});
    s.receive(&reply("scenes",json!({"currentProgramSceneName":"Game","scenes":[{"sceneName":"End"},{"sceneName":"Game"}]})));
    assert_eq!(s.shown["scenes"], json!(["Game", "End"]));
    s.receive(&reply("special", json!({"desktop1":"PC","mic1":"Mic"})));
    s.receive(&reply("mic", json!({"inputMuted":false})));
    s.receive(&json!({"op":5,"d":{"eventType":"InputMuteStateChanged","eventData":{"inputName":"PC","inputMuted":true}}}));
    assert_eq!(s.shown["mic"], false);
    s.receive(&json!({"op":5,"d":{"eventType":"InputMuteStateChanged","eventData":{"inputName":"Mic","inputMuted":true}}}));
    assert_eq!(s.shown["mic"], true);
    s.receive(&reply(
        "record",
        json!({"outputActive":true,"outputPaused":false,"outputDuration":5000}),
    ));
    assert_eq!(s.shown["record"]["ms"], 5000);
    s.out.clear();
    s.order(&json!({"op":"scene","name":"End"}));
    assert_eq!(s.out[0]["d"]["requestData"]["sceneName"], "End");
    s.receive(
        &json!({"op":7,"d":{"requestId":"order","requestStatus":{"result":false,"comment":"No"}}}),
    );
    assert_eq!(s.note.as_deref(), Some("No"));
}

#[test]
fn a_whole_visit_to_obs() {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = door.local_addr().unwrap().to_string();
    let (ready, visit) = channel();
    let server = std::thread::spawn(move || {
        let mut seen = Vec::new();
        let (stream, _) = door.accept().unwrap();
        let mut ws = tungstenite::accept(stream).unwrap();
        let send = |ws: &mut WebSocket<TcpStream>, v: Value| {
            ws.send(Message::text(v.to_string())).unwrap()
        };
        send(&mut ws, json!({"op":0,"d":{"rpcVersion":1}}));
        let hello: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
        assert_eq!(hello["op"], 1);
        send(&mut ws, json!({"op":2,"d":{}}));
        while seen.last().is_none_or(|k| k != "ToggleRecord") {
            let v: Value = serde_json::from_str(ws.read().unwrap().to_text().unwrap()).unwrap();
            seen.push(v["d"]["requestType"].as_str().unwrap().to_owned());
            let _ = ready.send(());
        }
        // A wrong password closes the connection with this number.
        let _ = ws.close(Some(tungstenite::protocol::CloseFrame {
            code: 4009.into(),
            reason: "".into(),
        }));
        while ws.read().is_ok() {}
    });
    let (app, orders) = channel();
    let job = std::thread::spawn(move || {
        studio(
            &host,
            String::new(),
            false,
            &TEST,
            &orders,
            &mut Tries::default(),
        )
    });
    // An order from before the connection stands is dropped.
    visit.recv_timeout(Duration::from_secs(20)).unwrap();
    app.send(json!({"op":"record"})).unwrap();
    assert!(matches!(job.join().unwrap(), End::Password));
    server.join().unwrap();
}

/// Answers one request after another and notes what was asked. A request that comes
/// twice, because its connection broke off, gets the same answer again.
fn house(answers: Vec<Value>) -> (String, Arc<Mutex<Vec<String>>>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", door.local_addr().unwrap());
    let asked = Arc::new(Mutex::new(Vec::<String>::new()));
    let notes = asked.clone();
    std::thread::spawn(move || {
        let answers = Arc::new(answers);
        for c in door.incoming().flatten() {
            let (answers, notes) = (answers.clone(), notes.clone());
            std::thread::spawn(move || visit(c, &answers, &notes));
        }
    });
    (base, asked)
}

/// Like real light systems, this leaves it to the visitor to end the connection. Ad blockers
/// that filter traffic inside the computer lose answers when the house hangs up first.
fn visit(mut c: TcpStream, all: &[Value], notes: &Mutex<Vec<String>>) -> std::io::Result<()> {
    while let Some(text) = request(&mut c)? {
        let mut notes = notes.lock().unwrap();
        if notes.last() != Some(&text) {
            notes.push(text)
        }
        let body = all[notes.len() - 1].to_string();
        drop(notes);
        let head = "HTTP/1.1 200 OK\r\ncontent-type: application/json";
        let size = body.len();
        c.write_all(format!("{head}\r\ncontent-length: {size}\r\n\r\n{body}").as_bytes())?;
    }
    Ok(())
}

/// Nothing when the visitor is gone.
fn request(c: &mut TcpStream) -> std::io::Result<Option<String>> {
    let mut text = String::new();
    let mut part = [0; 2048];
    loop {
        let n = c.read(&mut part)?;
        if n == 0 {
            return Ok(None);
        }
        text.push_str(&String::from_utf8_lossy(&part[..n]));
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let size = head
            .to_lowercase()
            .lines()
            .find_map(|l| l.strip_prefix("content-length: ")?.parse().ok())
            .unwrap_or(0);
        if body.len() >= size {
            return Ok(Some(text));
        }
    }
}

#[test]
fn hue_rooms_and_lamps() {
    let (base, asked) = house(vec![
        json!({"1":{"name":"Office","type":"Room","state":{"any_on":true},"action":{"bri":127}},"2":{"name":"x","type":"Entertainment"}}),
        json!({"4":{"name":"Desk","state":{"on":false,"bri":254}}}),
        json!([{"success":{}}]),
        json!([{"error":{"type":1}}]),
    ]);
    let h = Home {
        hue: true,
        base,
        token: "me".into(),
        print: None,
    };
    let http = client(None);
    let rows = h.rows(&http).unwrap();
    assert_eq!(
        rows[0],
        json!({"id":"g1","name":"Office","room":true,"on":true,"level":50.})
    );
    assert_eq!(rows[1]["id"], "l4");
    assert!(h.set(&http, "g1", true, Some(50)));
    assert!(!h.set(&http, "l../x", true, None));
    assert_eq!(h.get(&http, "lights"), Err("denied"));
    let asked = asked.lock().unwrap();
    assert!(asked[2].starts_with("PUT /api/me/groups/1/action"));
    let body = asked[2].rsplit("\r\n").next().unwrap();
    let body: Value = serde_json::from_str(body).unwrap();
    assert_eq!(body, json!({"on": true, "bri": 127}));
}

#[test]
fn home_assistant_lights_and_plugs() {
    let (base, asked) = house(vec![
        json!([
            {"entity_id":"switch.fan","state":"off","attributes":{"friendly_name":"Fan"}},
            {"entity_id":"light.desk","state":"on","attributes":{"friendly_name":"Desk","brightness":128}},
            {"entity_id":"light.hall","state":"off","attributes":{"supported_color_modes":["onoff"]}},
            {"entity_id":"light.gone","state":"unavailable","attributes":{}},
            {"entity_id":"sensor.x","state":"1","attributes":{}}]),
        json!([]),
        json!([]),
    ]);
    let h = Home {
        hue: false,
        base,
        token: "secret".into(),
        print: None,
    };
    let http = client(None);
    let rows = h.rows(&http).unwrap();
    let ids: Vec<_> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["light.desk", "light.hall", "switch.fan"]);
    assert_eq!(
        (&rows[0]["level"], &rows[1]["level"]),
        (&json!(50.), &Value::Null)
    );
    assert!(h.set(&http, "all", false, None));
    assert!(h.set(&http, "switch.fan", true, Some(40)));
    let asked = asked.lock().unwrap();
    assert!(asked[1].starts_with("POST /api/services/light/turn_off"));
    assert!(
        asked[1]
            .to_lowercase()
            .contains("authorization: bearer secret")
    );
    assert!(asked[2].ends_with(r#"{"entity_id":"switch.fan"}"#));
}

#[test]
fn home_assistant_and_the_rest_of_the_house() {
    let (base, asked) = house(vec![
        json!([["Hall", ["lock.front"]]]),
        json!([{"entity_id":"lock.front","state":"locked","attributes":{"friendly_name":"Front door"}}]),
        json!([]),
    ]);
    let h = Home {
        hue: false,
        base,
        token: "secret".into(),
        print: None,
    };
    let http = client(None);
    let rooms = h.rooms(&http).unwrap();
    let (lights, rest) = h.look(&http, Some(&rooms)).unwrap();
    assert!(lights.is_empty());
    assert_eq!(rest.unwrap()["things"][0]["room"], "Hall");
    assert!(h.act(&http, &json!({"id":"lock.front","act":"unlock"})));
    assert!(!h.act(&http, &json!({"id":"lock.front","act":"break"})));
    let asked = asked.lock().unwrap();
    assert!(asked[0].starts_with("POST /api/template"));
    assert!(asked[2].starts_with("POST /api/services/lock/unlock"));
    assert_eq!(asked.len(), 3);
}

#[test]
fn tokens_stay_at_home() {
    assert_eq!(
        address(true, "192.168.1.20").unwrap(),
        "https://192.168.1.20"
    );
    for bad in ["8.8.8.8", "evil.com", "192.168.1.20/x", ""] {
        assert!(address(true, bad).is_err(), "{bad}");
    }
    for good in [
        "http://homeassistant.local:8123/",
        "http://10.0.0.4:8123",
        "https://my.duckdns.org",
    ] {
        assert!(address(false, good).is_ok(), "{good}");
    }
    for bad in [
        "http://my.duckdns.org",
        "10.0.0.4",
        "https://a@b.com",
        "ftp://x",
    ] {
        assert!(address(false, bad).is_err(), "{bad}");
    }
}

const QUICK: [Duration; 2] = [Duration::from_millis(1); 2];
/// Keeps tests away from the real password.
const TEST: Vault = Vault("Margo test - OBS");

/// Hangs up on everyone and counts them.
fn wall() -> (String, Arc<AtomicUsize>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = door.local_addr().unwrap().to_string();
    let count = Arc::new(AtomicUsize::new(0));
    let seen = count.clone();
    std::thread::spawn(move || {
        for _ in door.incoming() {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    (host, count)
}

/// How many came until it stayed quiet for a while. A busy computer may need long for the
/// first ones, so this waits for `least` of them before it believes the silence.
fn settled(count: &AtomicUsize, least: usize) -> usize {
    let until = Instant::now() + Duration::from_secs(20);
    let mut last = 0;
    while Instant::now() < until {
        std::thread::sleep(Duration::from_millis(400));
        let now = count.load(Ordering::SeqCst);
        if now == last && now >= least {
            return now;
        }
        last = now
    }
    panic!("{last} came, and not {least} followed by silence");
}

#[test]
fn obs_gives_up_until_it_is_asked_again() {
    let (host, count) = wall();
    let (app, orders) = channel();
    let job = std::thread::spawn(move || obs(orders, Tries::new(&QUICK), TEST));
    let connect = json!({"op":"connect","host":host});
    app.send(connect.clone()).unwrap();
    assert_eq!(settled(&count, 3), 3);
    app.send(json!({"op":"record"})).unwrap();
    assert_eq!(settled(&count, 3), 3);
    app.send(connect).unwrap();
    assert_eq!(settled(&count, 6), 6);
    drop(app);
    job.join().unwrap();
}

#[test]
fn lights_give_up_until_they_are_asked_again() {
    let (host, count) = wall();
    let (app, orders) = channel();
    let load = move || {
        Ok(Some(Home {
            hue: false,
            base: format!("http://{host}"),
            token: "x".into(),
            print: None,
        }))
    };
    let job = std::thread::spawn(move || lights(orders, Tries::new(&QUICK), load, |_| {}));
    app.send(json!({"op":"open"})).unwrap();
    let first = settled(&count, 1);
    app.send(json!({"op":"open"})).unwrap();
    settled(&count, first + 1);
    drop(app);
    job.join().unwrap();
}

/// A cancel may come while the light system still answers.
#[test]
fn new_lights_are_saved_only_when_told() {
    for (after, saves) in [(None, false), (Some("open"), false), (Some("keep"), true)] {
        let (base, _) = house(vec![json!([])]);
        let kept = Arc::new(Mutex::new(Vec::new()));
        let notes = kept.clone();
        let save = move |h: &Home| notes.lock().unwrap().push(h.token.clone());
        let (app, orders) = channel();
        app.send(json!({"op":"connect","hue":false,"host":base,"token":"new"}))
            .unwrap();
        if let Some(op) = after {
            app.send(json!({"op":op})).unwrap()
        }
        drop(app);
        lights(orders, Tries::new(&QUICK), || Ok(None), save);
        assert_eq!(!kept.lock().unwrap().is_empty(), saves, "{after:?}");
    }
}

#[test]
fn an_empty_address_is_no_address() {
    assert_eq!(studio_address("  "), None);
    assert_eq!(studio_address(" pc ").as_deref(), Some("pc:4455"));
    assert_eq!(studio_address("pc:1").as_deref(), Some("pc:1"));
}

#[test]
#[ignore = "uses the password store of the system"]
fn forgetting_obs_clears_the_password() {
    TEST.save("secret").unwrap();
    let (tx, rx) = channel();
    let end = std::thread::spawn(move || obs(rx, Tries::new(&QUICK), TEST));
    tx.send(json!({"op":"forget"})).unwrap();
    drop(tx);
    end.join().unwrap();
    assert_eq!(TEST.load(), Ok(None));
}

#[test]
fn failures_say_why() {
    let v = said("setup", id!("player-lights-too-late"));
    assert_eq!(v["lights"]["why"], "player-lights-too-late");
    assert_ne!(v["lights"]["note"], "player-lights-too-late");
}

#[test]
fn answers_name_the_attempt_they_belong_to() {
    follow(&json!({"op":"connect","try":7}));
    assert_eq!(tagged(json!({"obs":{}}))["try"], 7);
    // Later orders belong to the same connection, until something else is asked for.
    follow(&json!({"op":"set"}));
    assert_eq!(tagged(json!({}))["try"], 7);
    follow(&json!({"op":"open"}));
    assert_eq!(tagged(json!({}))["try"], 0);
}

#[test]
fn a_password_that_failed_is_not_used_again() {
    let old = Some(("a:1".to_owned(), Some("wrong".to_owned())));
    let ask = |m: Value| studio_wanted(&m, old.clone()).unwrap().1;
    assert_eq!(ask(json!({"host":"a:1"})).as_deref(), Some("wrong"));
    assert_eq!(ask(json!({"host":"a:1","saved":true})), None);
    assert_eq!(ask(json!({"host":"b:1"})), None);
}

#[test]
fn a_bridge_is_known_by_its_certificate() {
    let read = |text: &str| Home::read(text).unwrap();
    let old = read(r#"{"hue":true,"base":"https://10.0.0.2","token":"me"}"#);
    // Saved before Margo remembered it, so the next answer tells.
    assert_eq!(old.trust().unwrap().print(), None);
    let new = read(r#"{"hue":true,"base":"https://10.0.0.2","token":"me","print":"ab"}"#);
    assert_eq!(new.trust().unwrap().print().as_deref(), Some("ab"));
    // Home Assistant needs a certificate that somebody vouches for.
    let other = read(r#"{"hue":false,"base":"https://home.example","token":"me"}"#);
    assert!(other.trust().is_none());
}
