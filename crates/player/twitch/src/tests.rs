//! Whole visits to a made-up Twitch on this computer.
use super::*;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::Mutex,
};
use tungstenite::Message;

/// What the made-up Twitch was asked: the method and address, and what came with it.
type Asked = (String, Value);
type Answer = fn(&str) -> (u16, Value);

/// Answers requests until nobody asks any more.
fn serve(answer: Answer) -> (String, Receiver<Asked>) {
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", door.local_addr().unwrap());
    let (tx, asked) = channel();
    std::thread::spawn(move || {
        for stream in door.incoming().map_while(Result::ok) {
            let tx = tx.clone();
            std::thread::spawn(move || visit(stream, answer, &tx));
        }
    });
    (address, asked)
}

/// Goes on until the other side leaves, as Twitch does. Some computers with a VPN lose the
/// answer when this side leaves first.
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
    let mut length = 0;
    loop {
        let mut line = String::new();
        from.read_line(&mut line)?;
        let line = line.trim().to_lowercase();
        if let Some(n) = line.strip_prefix("content-length:") {
            length = n.trim().parse().unwrap_or(0)
        }
        if line.is_empty() {
            break;
        }
    }
    let mut body = vec![0; length];
    from.read_exact(&mut body)?;
    let what = first.rsplit_once(' ').map_or("", |(what, _)| what);
    let body = String::from_utf8_lossy(&body).into_owned();
    let sent = serde_json::from_str(&body).unwrap_or(json!(body));
    let _ = asked.send((what.into(), sent));
    let (status, v) = answer(what);
    let v = v.to_string();
    write!(
        from.get_mut(),
        "HTTP/1.1 {status} x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{v}",
        v.len()
    )?;
    Ok(true)
}

/// A worker that talks to it, the way in, and what the app hears.
fn work(places: Places, store: Store) -> (Door, Receiver<Value>) {
    let (tx, rx) = channel();
    let (out, told) = channel();
    let tell = Box::new(move |v| {
        let _ = out.send(v);
    });
    let mut worker = Worker::new(tx.clone(), places, store, tell);
    std::thread::spawn(move || worker.run(&rx));
    (Door(tx), told)
}

/// Waits until the app hears something about a part.
fn hear(told: &Receiver<Value>, part: &str) -> Value {
    loop {
        let v = told.recv_timeout(Duration::from_secs(10)).expect(part);
        if !v["twitch"][part].is_null() {
            return v["twitch"][part].clone();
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

static KEPT: Mutex<Option<String>> = Mutex::new(None);

const KEEPS: Store = Store {
    load: || Ok(KEPT.lock().unwrap().clone()),
    save: |text| *KEPT.lock().unwrap() = Some(text.into()),
    clear: || *KEPT.lock().unwrap() = None,
};

/// Somebody who signed in before.
const KNOWN: Store = Store {
    load: || {
        Ok(Some(
            json!({"access":"a","refresh":"b","until":api::now() + 9_000}).to_string(),
        ))
    },
    save: |_| {},
    clear: || {},
};

fn answer(what: &str) -> (u16, Value) {
    let user = json!({"id":"1","login":"kim","display_name":"Kim","broadcaster_type":"affiliate"});
    let v = match what {
        "POST /device" => json!({"device_code":"d","user_code":"ABCD","interval":1,
            "verification_uri":"https://www.twitch.tv/activate","expires_in":1800}),
        "POST /token" => json!({"access_token":"a","refresh_token":"b","expires_in":14_000}),
        "GET /validate" | "POST /revoke" => json!({}),
        "GET /users" => json!({"data":[user]}),
        "GET /users?login=nova" => {
            json!({"data":[{"id":"2","login":"nova","display_name":"Nova"}]})
        }
        "GET /streams/followed?user_id=1" => json!({"data":[{"user_id":"2","user_login":"nova",
            "user_name":"Nova","game_name":"Chess","viewer_count":58,
            "started_at":"2026-12-26T10:00:00Z"}]}),
        "GET /channels/followed?user_id=1&first=1" => json!({"total":23}),
        "POST /eventsub/subscriptions" => json!({"data":[{"id":"s"}]}),
        "POST /chat/messages" => json!({"data":[{"is_sent":true}]}),
        "POST /streams/markers" => return (404, json!({"message":"not live"})),
        _ => json!({"data":[]}),
    };
    (200, v)
}

fn places(web: &str, socket: &str) -> Places {
    Places {
        id: web.into(),
        api: web.into(),
        socket: socket.into(),
    }
}

#[test]
fn signing_in_and_out() {
    let (web, all) = serve(answer);
    let (door, told) = work(places(&web, "ws://127.0.0.1:1/"), KEEPS);
    door.send(json!({"op":"open","app":"x","wants":{}}));
    assert_eq!(hear(&told, "state"), "expired");
    door.send(json!({"op":"connect","try":7,"wants":{"live":true}}));
    let first = told.recv_timeout(Duration::from_secs(10)).unwrap();
    assert_eq!(
        (&first["try"], &first["twitch"]["code"]),
        (&json!(7), &json!("ABCD"))
    );
    assert_eq!(hear(&told, "me")["login"], "kim");
    assert_eq!(hear(&told, "state"), "ready");
    let live = hear(&told, "live");
    assert_eq!(
        (&live["follows"], &live["all"][0]["viewers"]),
        (&json!(23), &json!(58))
    );
    assert!(KEPT.lock().unwrap().is_some());
    let (_, form) = asked(&all, "/device");
    assert!(
        form.as_str()
            .unwrap()
            .starts_with("client_id=x&scopes=user")
    );
    door.send(json!({"op":"forget"}));
    asked(&all, "/revoke");
    door.send(json!({"op":"open"}));
    assert_eq!(hear(&told, "state"), "expired");
    assert!(KEPT.lock().unwrap().is_none());
}

#[test]
fn a_page_elsewhere_is_never_opened() {
    let (web, _all) = serve(|_| {
        let link = "https://twitch.example/activate";
        let v = json!({"device_code":"d","user_code":"A","verification_uri":link,"expires_in":90});
        (200, v)
    });
    let (door, told) = work(places(&web, "ws://127.0.0.1:1/"), KNOWN);
    door.send(json!({"op":"connect","app":"x"}));
    assert_eq!(hear(&told, "state"), "denied");
}

#[test]
fn a_refused_renewal_asks_for_a_new_sign_in() {
    let (web, _all) = serve(|_| (401, json!({"message":"Invalid refresh token"})));
    let (door, told) = work(places(&web, "ws://127.0.0.1:1/"), KNOWN);
    door.send(json!({"op":"open","app":"x"}));
    assert_eq!(hear(&told, "state"), "expired");
}

#[test]
fn no_network_is_tried_again() {
    let (door, told) = work(places("http://127.0.0.1:1/", "ws://127.0.0.1:1/"), KNOWN);
    door.send(json!({"op":"open","app":"x"}));
    assert_eq!(hear(&told, "state"), "lost");
    // A button says that nothing happens.
    door.send(json!({"op":"clip"}));
    assert_eq!(hear(&told, "note"), "Twitch does not answer");
}

#[test]
fn a_twitch_that_was_given_up_is_still_looked_for() {
    let (tx, _rx) = channel();
    let (out, told) = channel();
    let nowhere = places("http://127.0.0.1:1/", "ws://127.0.0.1:1/");
    let tell = Box::new(move |v| {
        let _ = out.send(v);
    });
    let mut worker = Worker::new(tx, nowhere, KNOWN, tell);
    worker.tries = Tries::new(&[]);
    worker.order(&json!({"op":"open","app":"x"}));
    worker.tries = Tries::new(&[]);
    worker.work();
    assert_eq!(hear(&told, "state"), "stopped");
    assert!(worker.on && worker.due.contains_key("enter"));
}

#[test]
fn a_store_that_does_not_open_is_no_missing_sign_in() {
    static OPENS: Mutex<bool> = Mutex::new(false);
    let store = Store {
        load: || {
            let opens = *OPENS.lock().unwrap();
            if opens { (KNOWN.load)() } else { Err(()) }
        },
        ..KNOWN
    };
    let (web, _all) = serve(answer);
    let (door, told) = work(places(&web, "ws://127.0.0.1:1/"), store);
    door.send(json!({"op":"open","app":"x"}));
    assert_eq!(hear(&told, "state"), "locked");
    *OPENS.lock().unwrap() = true;
    door.send(json!({"op":"open"}));
    assert_eq!(hear(&told, "state"), "ready");
}

#[test]
fn a_refusal_does_not_mean_that_a_channel_is_missing() {
    let (web, _all) = serve(|what| match what {
        "GET /users?login=nova" | "GET /channels/ads?broadcaster_id=1" => (429, json!({})),
        _ => answer(what),
    });
    let (tx, _rx) = channel();
    let mut worker = Worker::new(
        tx,
        places(&web, "ws://127.0.0.1:1/"),
        KNOWN,
        Box::new(|_| {}),
    );
    worker.order(&json!({"op":"open","app":"x","wants":{"ones":["nova"],"ads":true}}));
    worker.work();
    assert!(!worker.known.is_empty() && !worker.known.contains_key("nova"));
    assert_eq!(worker.feed.ads["unknown"], true);
}

fn message(kind: &str, session: &Value) -> Value {
    json!({"metadata":{"message_type":kind},"payload":{"session":session}})
}

fn says(ws: &mut tungstenite::WebSocket<TcpStream>, v: &Value) {
    ws.send(Message::text(v.to_string())).unwrap()
}

#[test]
fn a_chat_is_followed_even_when_the_line_moves() {
    let (web, all) = serve(answer);
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let socket = format!("ws://{}/", door.local_addr().unwrap());
    let place = socket.clone();
    let (go, wait) = channel::<()>();
    let server = std::thread::spawn(move || {
        let mut first = tungstenite::accept(door.accept().unwrap().0).unwrap();
        says(
            &mut first,
            &message("session_welcome", &json!({"id":"one"})),
        );
        wait.recv().unwrap();
        // An address of somebody else is not followed.
        for url in ["ws://127.0.0.1:1/".to_owned(), format!("{place}moved")] {
            let moved = message("session_reconnect", &json!({"reconnect_url":url}));
            says(&mut first, &moved)
        }
        let mut second = tungstenite::accept(door.accept().unwrap().0).unwrap();
        says(
            &mut second,
            &message("session_welcome", &json!({"id":"two"})),
        );
        let line = json!({"broadcaster_user_login":"nova","message_id":"m","chatter_user_id":"7",
            "chatter_user_name":"Pip","message":{"text":"hi"}});
        for id in ["a", "a", "b"] {
            let mut said = message("notification", &Value::Null);
            said["metadata"]["message_id"] = json!(id);
            said["metadata"]["subscription_type"] = json!("channel.chat.message");
            said["payload"]["event"] = line.clone();
            said["payload"]["event"]["message"]["text"] = json!(id);
            says(&mut second, &said)
        }
        wait.recv().unwrap();
        let mut over = message("revocation", &Value::Null);
        over["payload"]["subscription"] = json!({"id":"s","status":"chat_user_banned"});
        says(&mut second, &over);
        wait.recv().unwrap();
    });
    let (orders, told) = work(places(&web, &socket), KNOWN);
    orders.send(json!({"op":"open","app":"x","wants":{"chats":["nova"]}}));
    for _ in 0..4 {
        let (_, body) = asked(&all, "/eventsub");
        assert_eq!(body["transport"]["session_id"], "one");
        assert_eq!(
            body["condition"],
            json!({"broadcaster_user_id":"2","user_id":"1"})
        );
    }
    go.send(()).unwrap();
    // The same message twice counts once.
    assert_eq!(hear(&told, "chat")["line"]["text"], "a");
    assert_eq!(hear(&told, "chat")["line"]["text"], "b");
    orders.send(json!({"op":"say","channel":"nova","text":"hey","reply":"m"}));
    let (_, body) = asked(&all, "/chat/messages");
    assert_eq!(
        body,
        json!({"broadcaster_id":"2","sender_id":"1","message":"hey","reply_parent_message_id":"m"})
    );
    orders.send(json!({"op":"marker"}));
    assert_eq!(hear(&told, "note"), "Works only while you are live");
    go.send(()).unwrap();
    let banned = json!({"channel":"nova","how":"banned"});
    assert_eq!(hear(&told, "barred"), banned);
    go.send(()).unwrap();
    server.join().unwrap();
}

/// Whatever is due must be taken from the list, or the worker would never rest again.
#[test]
fn nothing_that_is_not_shown_keeps_it_awake() {
    let (web, _all) = serve(answer);
    let (tx, _rx) = channel();
    let places = places(&web, "ws://127.0.0.1:1/");
    let mut worker = Worker::new(tx, places, KNOWN, Box::new(|_| {}));
    worker.order(&json!({"op":"open","app":"x","wants":{"live":true}}));
    worker.work();
    assert!(worker.me.is_some() && worker.follows == 23);
    worker.order(&json!({"op":"wants","wants":{}}));
    // Much later, when everything on the list is due.
    let now = Instant::now();
    worker.due.values_mut().for_each(|at| *at = now);
    worker.work();
    assert!(worker.due.values().all(|at| *at > now), "{:?}", worker.due);
}

#[test]
fn a_chat_that_nobody_sees_ends_and_comes_back() {
    let (web, all) = serve(answer);
    let door = TcpListener::bind("127.0.0.1:0").unwrap();
    let socket = format!("ws://{}/", door.local_addr().unwrap());
    let (over, ended) = channel::<()>();
    let server = std::thread::spawn(move || {
        let mut first = tungstenite::accept(door.accept().unwrap().0).unwrap();
        let welcome = |id| message("session_welcome", &json!({"id":id}));
        says(&mut first, &welcome("one"));
        // Nothing comes from the helper but the end.
        while first.read().is_ok_and(|m| !m.is_close()) {}
        over.send(()).unwrap();
        let mut second = tungstenite::accept(door.accept().unwrap().0).unwrap();
        says(&mut second, &welcome("two"));
        let _ = second.read();
    });
    let (orders, _told) = work(places(&web, &socket), KNOWN);
    let follows = |session: &str| {
        for _ in 0..4 {
            let (_, body) = asked(&all, "/eventsub");
            assert_eq!(body["transport"]["session_id"], session);
        }
    };
    orders.send(json!({"op":"open","app":"x","wants":{"chats":["nova"]}}));
    follows("one");
    orders.send(json!({"op":"wants","wants":{}}));
    ended.recv_timeout(Duration::from_secs(10)).unwrap();
    orders.send(json!({"op":"wants","wants":{"chats":["nova"]}}));
    follows("two");
    orders.send(json!({"op":"close"}));
    server.join().unwrap();
}
