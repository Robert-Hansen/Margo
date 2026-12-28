use super::*;

fn sent(voice: &mut Voice) -> Vec<Value> {
    let all = std::mem::take(&mut voice.out);
    all.into_iter()
        .filter_map(|o| match o {
            Out::Discord(v) => Some(v),
            _ => None,
        })
        .collect()
}

fn told(voice: &mut Voice) -> Vec<Value> {
    let all = std::mem::take(&mut voice.out);
    all.into_iter()
        .filter_map(|o| match o {
            Out::App(v) => Some(v),
            _ => None,
        })
        .collect()
}

fn reply(voice: &mut Voice, tag: &str, data: Value) {
    voice.message(&json!({"cmd":"X","nonce":format!("{tag}#9"),"data":data}))
}

fn joined() -> Voice {
    let mut v = Voice::default();
    reply(&mut v, "authenticate", json!({}));
    reply(
        &mut v,
        "servers",
        json!({"guilds":[{"id":"5","name":"Home"}]}),
    );
    v.out.clear();
    v
}

fn channel(id: &str) -> Value {
    json!({"id":id,"guild_id":"5","name":"Gaming","voice_states":[
        {"nick":"Al","volume":80,"mute":true,"user":{"id":"1","username":"alex","avatar":"abc"},"voice_state":{"self_mute":true}},
        {"nick":null,"user":{"id":"2","username":"sam","avatar":"../x"},"voice_state":{"self_deaf":true}}]})
}

#[test]
fn a_call_lists_people_and_follows_its_channel() {
    let mut v = joined();
    reply(&mut v, "call", channel("10"));
    let url = "https://cdn.discordapp.com/avatars/1/abc.png?size=128";
    assert!(v.out.contains(&Out::Picture("abc".into(), url.into())));
    assert_eq!(
        told(&mut v),
        [
            json!({"call":{"id":"10","name":"Gaming","server":"Home","people":[
            {"id":"1","name":"Al","avatar":"abc","mute":true,"deaf":false,"volume":80.,"quiet":true},
            {"id":"2","name":"sam","avatar":null,"mute":true,"deaf":true,"volume":100.,"quiet":false}]}})
        ]
    );
    // The same channel is not followed twice, and pictures load once.
    reply(&mut v, "call", channel("10"));
    assert!(!v.out.iter().any(|o| matches!(o, Out::Picture(..))));
    assert!(sent(&mut v).is_empty());
    reply(&mut v, "call", channel("11"));
    let all = sent(&mut v);
    let count = |cmd: &str, id: &str| {
        all.iter()
            .filter(|m| m["cmd"] == cmd && m["args"]["channel_id"] == id)
            .count()
    };
    assert_eq!(
        (count("UNSUBSCRIBE", "10"), count("SUBSCRIBE", "11")),
        (5, 5)
    );
    reply(&mut v, "call", Value::Null);
    assert_eq!(told(&mut v), [json!({"call":null})]);
}

#[test]
fn many_changes_ask_only_once_more() {
    let mut v = joined();
    v.looking = None;
    for _ in 0..5 {
        v.message(&json!({"cmd":"DISPATCH","evt":"VOICE_STATE_UPDATE","data":{}}));
    }
    assert_eq!(sent(&mut v).len(), 1);
    reply(&mut v, "call", Value::Null);
    assert_eq!(sent(&mut v).len(), 1);
    reply(&mut v, "call", Value::Null);
    assert!(sent(&mut v).is_empty());
}

#[test]
fn commands_need_permission() {
    let mut v = Voice::default();
    v.command(&json!({"op":"voice","mute":true}));
    assert!(v.out.is_empty());
    let mut v = joined();
    v.command(&json!({"op":"voice","mute":true}));
    assert_eq!(sent(&mut v)[0]["args"], json!({"mute":true}));
    v.command(&json!({"op":"join","id":"10"}));
    assert_eq!(sent(&mut v)[0]["args"]["force"], false);
    v.channel = Some("10".into());
    v.command(&json!({"op":"join","id":"11"}));
    assert_eq!(sent(&mut v)[0]["args"]["force"], true);
    v.command(&json!({"op":"leave"}));
    assert_eq!(sent(&mut v)[0]["args"], json!({"channel_id":null}));
    v.command(&json!({"op":"join","id":"x"}));
    assert!(v.out.is_empty());
}

#[test]
fn only_voice_channels_are_offered() {
    let mut v = joined();
    let all = json!({"channels":[{"id":"1","name":"chat","type":0},{"id":"2","name":"Talk","type":2},{"id":"3","name":"Stage","type":13}]});
    reply(&mut v, "channels:5", all);
    assert_eq!(
        told(&mut v),
        [json!({"server":"5","channels":[{"id":"2","name":"Talk"},{"id":"3","name":"Stage"}]})]
    );
}

#[test]
fn a_refused_request_returns_to_the_connect_button() {
    let mut v = Voice::default();
    v.authorize("print", false);
    assert_eq!(told(&mut v)[0]["state"], "asking");
    v.message(&json!({"evt":"ERROR","nonce":"authorize#1","data":{"code":5000}}));
    assert_eq!(told(&mut v)[0]["state"], "connect");
    v.message(&json!({"evt":"ERROR","nonce":"authenticate#1","data":{"code":4009}}));
    assert_eq!(v.out, [Out::Rejected]);
}

#[test]
fn messages_need_their_own_permission() {
    let mut v = joined();
    v.authorize("print", true);
    let all = sent(&mut v);
    let scopes = all[0]["args"]["scopes"].as_array().unwrap();
    assert!(scopes.contains(&json!(MESSAGES)));
    // Refusing keeps the call working.
    v.message(&json!({"evt":"ERROR","nonce":"authorize#1","data":{"code":5000}}));
    assert_eq!(told(&mut v)[0]["state"], "ready");
    let mut data = json!({"title":"Al","body":"Hi","icon_url":"https://example.com/a.png"});
    v.message(&json!({"cmd":"DISPATCH","evt":"NOTIFICATION_CREATE","data":data}));
    assert!(!v.out.iter().any(|o| matches!(o, Out::Picture(..))));
    assert_eq!(
        told(&mut v),
        [json!({"message":{"title":"Al","body":"Hi","icon":null}})]
    );
    data["icon_url"] = json!("https://cdn.discordapp.com/avatars/1/a.jpg");
    v.message(&json!({"cmd":"DISPATCH","evt":"NOTIFICATION_CREATE","data":data}));
    assert!(v.out.iter().any(|o| matches!(o, Out::Picture(..))));
}

#[test]
fn one_person_can_be_turned_down() {
    let mut v = joined();
    v.command(&json!({"op":"person","id":"7","volume":900}));
    assert_eq!(sent(&mut v)[0]["args"], json!({"user_id":"7","volume":200}));
    v.command(&json!({"op":"person","id":"7","mute":true}));
    assert_eq!(sent(&mut v)[0]["args"], json!({"user_id":"7","mute":true}));
}

#[test]
fn secrets_are_long_and_new_each_time() {
    let (a, b) = (secret().unwrap(), secret().unwrap());
    assert!(a.0 != b.0 && a.0.len() == 64 && a.1.len() == 43);
    assert_eq!(encode(&[("a", "b c&"), ("d", "e")]), "a=b+c%26&d=e");
}

#[test]
fn frames_survive_a_round_trip() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    rt.block_on(async {
        let (mut a, mut b) = tokio::io::duplex(64);
        let body = vec![7u8; 5000];
        let copy = body.clone();
        let write = tokio::spawn(async move { send(&mut a, FRAME, &copy).await });
        assert_eq!(receive(&mut b).await.unwrap(), (FRAME, body));
        write.await.unwrap().unwrap();
    });
}

#[test]
fn a_discord_that_hangs_is_lost() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        // It takes the greeting and says nothing.
        let (ours, _theirs) = tokio::io::duplex(4096);
        let (_tx, mut commands) = unbounded_channel();
        let mut voice = Voice::default();
        let talk = talk(Box::new(ours), &mut voice, &mut commands);
        let end = tokio::time::timeout(Duration::from_secs(20), talk).await;
        assert!(matches!(end, Ok(End::Lost)));
    });
}

#[test]
fn it_gives_up_until_it_is_asked_again() {
    const QUICK: [Duration; 2] = [Duration::from_millis(1); 2];
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let count = std::cell::Cell::new(0);
    let (tx, mut commands) = unbounded_channel();
    rt.block_on(async {
        let open = async || {
            count.set(count.get() + 1);
            None
        };
        let person = async {
            // A busy computer may need longer, and none may follow.
            let settled = async |least| {
                let until = std::time::Instant::now() + Duration::from_secs(20);
                while count.get() < least && std::time::Instant::now() < until {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
                count.get()
            };
            assert_eq!(settled(3).await, 3);
            tx.send(json!({"op":"connect"})).unwrap();
            assert_eq!(settled(6).await, 6);
            drop(tx)
        };
        tokio::join!(keep("1", &mut commands, Tries::new(&QUICK), open), person);
    });
}
