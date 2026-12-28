//! What Margo asks for and gets one answer to: lyrics, covers, ratings and pages.
use super::api;
use margo_player_engine::language;
use serde_json::{Value, json};
use std::{
    sync::atomic::{AtomicU64, Ordering::Relaxed},
    thread,
};

pub fn answer(
    service: &api::Service,
    m: &Value,
    wanted: &(dyn Fn() -> bool + Sync),
    send: &(dyn Fn(Value) -> bool + Sync),
) {
    let op = m["op"].as_str().unwrap_or_default();
    let id = m["id"].as_str().unwrap_or_default();
    match op {
        "lyrics" => {
            let mut reply = service.lyrics(m);
            reply["g"] = m["g"].clone();
            reply["token"] = m["token"].clone();
            send(reply);
        }
        "metadata" => {
            if let Some(found) = service.metadata(id) {
                send(json!({"g":m["g"],"metadata":found}));
            }
        }
        "cover" => {
            if let Some(data) = m["art"].as_str().and_then(|url| service.art(url, 256)) {
                send(json!({"g":m["g"],"cover":data}));
            }
        }
        "queue_art" => thumbnails(
            service,
            m["rows"].as_array().map_or(&[], Vec::as_slice),
            wanted,
            send,
        ),
        "radio" => {
            // No rows at all says that nobody answered.
            let rows = service.radio(id).ok();
            send(json!({"radio":true,"token":m["token"],"rows":rows}));
        }
        "add" => {
            let list = m["playlist"].as_str().unwrap_or_default();
            send(json!({"added":service.add(list, id)}));
        }
        "like" | "rating" => {
            let new = if m["liked"] == true {
                "LIKE"
            } else if m["disliked"] == true {
                "DISLIKE"
            } else {
                "INDIFFERENT"
            };
            let status = service.rating(id, (op == "like").then_some(new));
            send(
                json!({"rating":id,"version":m["version"],"liked":status.as_deref().map(|s|s=="LIKE"),"disliked":status.as_deref()==Some("DISLIKE")}),
            );
        }
        "suggest" => {
            let q = m["q"].as_str().unwrap_or_default();
            send(json!({"suggest":q,"words":service.suggest(q)}));
        }
        _ if op == "saved" || m.get("request").is_some() => {
            let picture = std::cell::RefCell::new(String::new());
            let result = service.rows(m, &|mut extra| {
                if let Some(url) = extra["front"]["art"].as_str() {
                    *picture.borrow_mut() = url.into()
                }
                let key = if extra.get("chips").is_some() {
                    "for"
                } else {
                    "page_for"
                };
                extra[key] = m["request"].clone();
                send(extra)
            });
            let rows = result.as_ref().ok();
            let page = if op == "saved" {
                json!({"epoch":m["epoch"],"saved":rows})
            } else {
                json!({"request":m["request"],"rows":rows.unwrap_or(&Vec::new()),"notice":result.as_ref().err().map_or("", |why| language::text(why))})
            };
            if send(page) {
                // The page shows its own cover large, so it comes sharper than the others.
                if let Some(data) = service.art(&picture.borrow(), 256) {
                    send(json!({"page_for":m["request"],"cover":data}));
                }
                let limit = if op == "saved" { 24 } else { usize::MAX };
                let rows = rows.map_or(&[][..], Vec::as_slice);
                thumbnails(service, &rows[..rows.len().min(limit)], wanted, send);
            }
        }
        _ => {}
    }
}

/// Load each picture once, four at a time, until a newer page replaces this one.
fn thumbnails(
    service: &api::Service,
    rows: &[Value],
    wanted: &(dyn Fn() -> bool + Sync),
    send: &(dyn Fn(Value) -> bool + Sync),
) {
    let mut seen = std::collections::HashSet::new();
    let urls: Vec<_> = rows
        .iter()
        .filter_map(|r| {
            r["art"]
                .as_str()
                .filter(|u| !u.is_empty() && seen.insert(*u))
        })
        .collect();
    let next = AtomicU64::new(0);
    thread::scope(|scope| {
        for _ in 0..urls.len().min(4) {
            scope.spawn(|| {
                while wanted()
                    && let Some(url) = urls.get(next.fetch_add(1, Relaxed) as usize)
                {
                    if let Some(data) = service.art(url, 128)
                        && !send(json!({"thumb":url,"cover":data}))
                    {
                        return;
                    }
                }
            });
        }
    });
}
