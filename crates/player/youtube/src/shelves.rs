//! Turns YouTube Music pages into the rows Margo draws. Pages differ in their
//! outer layout but share the same few item types, so one walk covers them all.
use serde_json::{Value, json};

pub fn valid_id(s: &str) -> bool {
    s.len() == 11
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

pub fn text(v: &Value) -> String {
    v["simpleText"].as_str().map_or_else(
        || {
            list(&v["runs"])
                .iter()
                .filter_map(|r| r["text"].as_str())
                .collect()
        },
        str::to_owned,
    )
}

/// The first value under `key` at any depth.
pub fn find<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    // Open branches, with the one to look at next on top.
    let mut open = vec![v];
    while let Some(branch) = open.pop() {
        if let Some(hit) = branch.get(key) {
            return Some(hit);
        }
        if let Some(list) = branch.as_array() {
            open.extend(list.iter().rev());
        } else if let Some(fields) = branch.as_object() {
            open.extend(fields.values().rev());
        }
    }
    None
}

fn clock(text: &str) -> Option<u64> {
    let parts: Vec<_> = text.trim().split(':').collect();
    if !(2..=3).contains(&parts.len()) {
        return None;
    }
    parts.iter().enumerate().try_fold(0u64, |sum, (i, part)| {
        if part.is_empty() || !part.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let n = part.parse::<u64>().ok()?;
        if i > 0 && (part.len() != 2 || n >= 60) {
            return None;
        }
        sum.checked_mul(60)?.checked_add(n)
    })
}

/// The smallest picture that still fills a cover, or the largest there is.
fn art(v: &Value) -> &str {
    let all = find(v, "thumbnails").map_or(&[][..], list);
    all.iter()
        .find(|t| t["width"].as_u64().is_some_and(|w| w >= 226))
        .or(all.last())
        .and_then(|t| t["url"].as_str())
        .unwrap_or_default()
}

/// The page a link opens and its type, such as ALBUM.
fn target(v: &Value) -> Option<(&str, &str)> {
    let page = &v["navigationEndpoint"]["browseEndpoint"];
    let kind = find(page, "pageType")?
        .as_str()?
        .strip_prefix("MUSIC_PAGE_TYPE_")?;
    Some((page["browseId"].as_str()?, kind))
}

/// Artists, album and length from the text runs beside a title.
#[derive(Default)]
struct Credits {
    artists: Vec<String>,
    artist_id: Option<String>,
    album: String,
    album_id: Option<String>,
    len: u64,
}

fn credits<'a>(parts: impl Iterator<Item = &'a Value>) -> Credits {
    let mut out = Credits::default();
    let mut plain = String::new();
    for (n, part) in parts.enumerate() {
        for run in list(&part["runs"]) {
            let name = run["text"].as_str().unwrap_or_default();
            match target(run) {
                Some((id, "ARTIST" | "USER_CHANNEL")) => {
                    out.artist_id.get_or_insert_with(|| id.into());
                    out.artists.push(name.trim().into());
                }
                Some((id, "ALBUM")) => {
                    out.album = name.into();
                    out.album_id = Some(id.into());
                }
                _ => {
                    if let Some(len) = clock(name) {
                        out.len = len;
                    }
                }
            }
        }
        if n == 0 {
            plain = text(part);
        }
    }
    if out.artists.is_empty() {
        // Artists without a page have no link. They come first, after the item type.
        out.artists.extend(
            plain
                .split('•')
                .map(str::trim)
                .find(|s| {
                    !s.is_empty()
                        && !matches!(*s, "Song" | "Video" | "Episode")
                        && clock(s).is_none()
                        && !s.ends_with(" plays")
                        && !s.ends_with(" views")
                })
                .map(str::to_owned),
        );
    }
    out
}

/// The title without a guest note, which lyrics services leave out.
fn bare(title: &str) -> &str {
    let lower = title.to_ascii_lowercase();
    [" (feat", " [feat", " (ft.", " [ft."]
        .iter()
        .filter_map(|mark| lower.find(mark))
        .min()
        .map_or(title, |at| &title[..at])
}

fn song(id: &str, title: &str, c: Credits, row: &Value) -> Value {
    let explicit = list(&row["badges"])
        .iter()
        .chain(list(&row["subtitleBadges"]))
        .any(|b| find(b, "iconType").is_some_and(|i| i == "MUSIC_EXPLICIT_BADGE"));
    json!({"id":id,"rating_id":id,"title":title,"song":bare(title),"explicit":explicit,
        "artist":c.artists.join(", "),"main_artist":c.artists.first().map_or("",String::as_str),"artist_id":c.artist_id,
        "album_title":c.album,"album_id":c.album_id,"len":c.len,"art":art(&row["thumbnail"])})
}

fn card(link: (&str, &str), title: &str, detail: &str, art: &str) -> Option<Value> {
    let id = match link.1 {
        "PLAYLIST" => link.0.strip_prefix("VL").unwrap_or(link.0),
        "ALBUM" | "ARTIST" | "USER_CHANNEL" | "LIBRARY_ARTIST" => link.0,
        _ => return None,
    };
    if title.is_empty() {
        return None;
    }
    Some(
        json!({"list":true,"id":id,"title":title,"artist":detail,"art":art,
        "album":link.1=="ALBUM","artist_page":!matches!(link.1,"ALBUM"|"PLAYLIST")}),
    )
}

/// One item, if this object holds a type the app can show.
fn item(v: &Value) -> Option<Option<Value>> {
    if let Some(row) = v.get("musicResponsiveListItemRenderer") {
        let columns: Vec<_> = list(&row["flexColumns"])
            .iter()
            .map(|c| &c["musicResponsiveListItemFlexColumnRenderer"]["text"])
            .collect();
        let title = columns.first().map(|t| text(t)).unwrap_or_default();
        let id = row["playlistItemData"]["videoId"].as_str().or_else(|| {
            find(columns.first()?, "watchEndpoint")
                .or_else(|| find(&row["overlay"], "watchEndpoint"))?["videoId"]
                .as_str()
        });
        let Some(id) = id.filter(|s| valid_id(s)) else {
            let detail = columns.get(1).map(|t| text(t)).unwrap_or_default();
            return Some(
                target(row).and_then(|to| card(to, &title, &detail, art(&row["thumbnail"]))),
            );
        };
        // Removed or blocked songs stay listed but cannot play.
        let gone =
            row["musicItemRendererDisplayPolicy"] == "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT";
        if gone || title.is_empty() {
            return Some(None);
        }
        let fixed = list(&row["fixedColumns"])
            .iter()
            .map(|c| &c["musicResponsiveListItemFixedColumnRenderer"]["text"]);
        let mut c = credits(columns.iter().skip(1).copied().chain(fixed.clone()));
        if c.len == 0 {
            c.len = fixed.clone().find_map(|t| clock(&text(t))).unwrap_or(0);
        }
        return Some(Some(song(id, &title, c, row)));
    }
    if let Some(row) = v.get("musicTwoRowItemRenderer") {
        let title = text(&row["title"]);
        let detail = text(&row["subtitle"]);
        let picture = art(&row["thumbnailRenderer"]);
        if let Some(id) = row["navigationEndpoint"]["watchEndpoint"]["videoId"]
            .as_str()
            .filter(|s| valid_id(s))
        {
            let mut out = song(id, &title, credits([&row["subtitle"]].into_iter()), row);
            out["art"] = json!(picture);
            return Some(Some(out));
        }
        return Some(target(row).and_then(|to| card(to, &title, &detail, picture)));
    }
    if let Some(row) = v.get("lockupViewModel") {
        let kind = match row["contentType"].as_str().unwrap_or_default() {
            "LOCKUP_CONTENT_TYPE_PLAYLIST" => "PLAYLIST",
            "LOCKUP_CONTENT_TYPE_ALBUM" => "ALBUM",
            _ => return Some(None),
        };
        let title = row["metadata"]["lockupMetadataViewModel"]["title"]["content"].as_str();
        let picture = find(&row["contentImage"], "sources")
            .and_then(|s| list(s).last()?["url"].as_str())
            .unwrap_or_default();
        return Some(card(
            (row["contentId"].as_str()?, kind),
            title.unwrap_or_default(),
            "",
            picture,
        ));
    }
    None
}

/// Every item on a page in order, at most `each` from one shelf. Items carry the
/// title of the shelf they came from.
pub fn rows(v: &Value, each: usize) -> Vec<Value> {
    fn walk(v: &Value, section: &str, each: usize, out: &mut Vec<Value>) {
        match v {
            Value::Object(o) => {
                if let Some(found) = item(v) {
                    if let Some(mut row) = found {
                        row["section"] = json!(section);
                        out.push(row);
                    }
                    return;
                }
                for key in [
                    "musicCarouselShelfRenderer",
                    "musicShelfRenderer",
                    "musicPlaylistShelfRenderer",
                    "gridRenderer",
                ] {
                    if let Some(shelf) = o.get(key) {
                        let head = shelf["header"]
                            .get("musicCarouselShelfBasicHeaderRenderer")
                            .unwrap_or(shelf);
                        let title = text(&head["title"]);
                        let mut some = Vec::new();
                        walk(&shelf["contents"], &title, each, &mut some);
                        walk(&shelf["items"], &title, each, &mut some);
                        some.truncate(each);
                        out.append(&mut some);
                        return;
                    }
                }
                for (key, x) in o {
                    if !matches!(key.as_str(), "menu" | "header" | "overlay" | "thumbnail") {
                        walk(x, section, each, out)
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, section, each, out)),
            _ => {}
        }
    }

    let mut out = Vec::new();
    walk(v, "", each, &mut out);
    out
}

pub fn songs(v: &Value) -> Vec<Value> {
    let mut all = rows(v, usize::MAX);
    all.retain(|r| r["list"] != true);
    all.iter_mut().for_each(|r| r["section"] = json!(""));
    all
}

/// Mood filters above Home, as a title and the value that opens it.
pub fn chips(page: &Value) -> Vec<(String, String)> {
    find(page, "chipCloudRenderer")
        .map_or(&[][..], |c| list(&c["chips"]))
        .iter()
        .filter_map(|c| {
            let c = &c["chipCloudChipRenderer"];
            let open = c["navigationEndpoint"]["browseEndpoint"]["params"].as_str()?;
            let name = text(&c["text"]);
            // Podcast pages hold shows and episodes, which the app does not play.
            (name != "Podcasts").then(|| (name, open.to_owned()))
        })
        .collect()
}

/// Search words that YouTube proposes.
pub fn suggestions(page: &Value) -> Vec<String> {
    let mut found = Vec::new();
    for section in list(&page["contents"]) {
        for row in list(&section["searchSuggestionsSectionRenderer"]["contents"]) {
            let words = text(&row["searchSuggestionRenderer"]["suggestion"]);
            if !words.is_empty() && !found.contains(&words) && found.len() < 7 {
                found.push(words)
            }
        }
    }
    found
}

/// The token for the rest of a list. `scope` must exclude other lists on the page.
pub fn more(scope: &Value) -> Option<&str> {
    find(scope, "continuationCommand")
        .map(|c| &c["token"])
        .or_else(|| find(scope, "nextContinuationData").map(|c| &c["continuation"]))?
        .as_str()
}

/// The best result of a mixed search.
fn best(top: &Value) -> Option<Value> {
    let run = list(&top["title"]["runs"]).first()?;
    let title = text(&top["title"]);
    let id = run["navigationEndpoint"]["watchEndpoint"]["videoId"].as_str();
    if let Some(id) = id.filter(|s| valid_id(s)) {
        let by = credits([&top["subtitle"]].into_iter());
        return Some(song(id, &title, by, top));
    }
    let picture = art(&top["thumbnail"]);
    card(target(run)?, &title, &text(&top["subtitle"]), picture)
}

/// Results of every kind, with the best one first.
pub fn results(v: &Value) -> Vec<Value> {
    const EACH: usize = 4;
    let mut all: Vec<Value> = find(v, "musicCardShelfRenderer")
        .and_then(best)
        .into_iter()
        .collect();
    let mut seen = std::collections::HashSet::new();
    all.append(&mut rows(v, EACH));
    // The app does not play podcasts, and has no page for people.
    all.retain(|r| {
        !matches!(
            r["section"].as_str(),
            Some("Podcasts" | "Episodes" | "Profiles")
        ) && seen.insert(r["id"].to_string())
    });
    all.iter_mut().for_each(|r| r["section"] = json!(""));
    all
}

/// What the page of an album or a playlist says above its songs.
pub fn front(page: &Value) -> Value {
    let head = find(page, "musicResponsiveHeaderRenderer").unwrap_or(&Value::Null);
    let by = credits([&head["straplineTextOne"]].into_iter());
    let owner = find(&head["facepile"], "content").and_then(Value::as_str);
    let by_name = if by.artists.is_empty() {
        owner.unwrap_or_default().to_owned()
    } else {
        by.artists.join(", ")
    };
    let words = text(&head["subtitle"]);
    let year = |s: &&str| s.len() == 4 && s.bytes().all(|c| c.is_ascii_digit());
    let year = words.split('•').map(str::trim).find(year);
    json!({"title":text(&head["title"]),"by":by_name,
        "year":year.unwrap_or_default(),"art":art(&head["thumbnail"])})
}

/// The name and the picture above the page of an artist.
pub fn artist(page: &Value) -> Value {
    let head = ["musicImmersiveHeaderRenderer", "musicVisualHeaderRenderer"]
        .iter()
        .find_map(|kind| find(page, kind))
        .unwrap_or(&Value::Null);
    let picture = head
        .get("foregroundThumbnail")
        .unwrap_or(&head["thumbnail"]);
    json!({"title":text(&head["title"]),"art":art(picture)})
}

/// Track rows of an album leave out what its header already says.
pub fn album(page: &Value, id: &str) -> Vec<Value> {
    let head = find(page, "musicResponsiveHeaderRenderer").unwrap_or(&Value::Null);
    let by = credits([&head["straplineTextOne"]].into_iter());
    let (title, picture) = (text(&head["title"]), art(&head["thumbnail"]));
    let tracks = find(page, "musicShelfRenderer").map_or(vec![], songs_in);
    tracks
        .into_iter()
        .map(|mut t| {
            t["album_title"] = json!(title);
            t["album_id"] = json!(id);
            t["art"] = json!(picture);
            if t["artist"] == "" {
                t["artist"] = json!(by.artists.join(", "));
                t["main_artist"] = json!(by.artists.first().map_or("", String::as_str));
                t["artist_id"] = json!(by.artist_id);
            }
            t
        })
        .collect()
}

fn songs_in(shelf: &Value) -> Vec<Value> {
    songs(&shelf["contents"])
}

/// Details for the song that is playing, from its queue entry.
pub fn details(page: &Value) -> Option<Value> {
    panel(find(page, "playlistPanelVideoRenderer")?)
}

fn panel(row: &Value) -> Option<Value> {
    let id = row["videoId"].as_str().filter(|s| valid_id(s))?;
    let c = credits([&row["longBylineText"], &row["lengthText"]].into_iter());
    Some(song(id, &text(&row["title"]), c, row))
}

/// Every song in a play queue. A song can bring its video along as a second version,
/// which is left out.
pub fn queue(page: &Value) -> Vec<Value> {
    find(page, "playlistPanelRenderer")
        .map_or(&[][..], |p| list(&p["contents"]))
        .iter()
        .filter_map(|v| {
            let song = find(v, "primaryRenderer").unwrap_or(v);
            panel(song.get("playlistPanelVideoRenderer")?)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queue_leaves_out_second_versions() {
        let song = |id: &str| json!({"playlistPanelVideoRenderer":{"videoId":id,"title":{"runs":[{"text":id}]}}});
        let both = json!({"playlistPanelVideoWrapperRenderer":{"primaryRenderer":song("aaaaaaaaaaa"),"counterpart":[{"counterpartRenderer":song("bbbbbbbbbbb")}]}});
        let page = json!({"x":{"playlistPanelRenderer":{"contents":[both,song("ccccccccccc"),{"automixPreviewVideoRenderer":{}}]}}});
        let ids: Vec<_> = queue(&page).iter().map(|v| v["id"].clone()).collect();
        assert_eq!(ids, ["aaaaaaaaaaa", "ccccccccccc"]);
    }

    fn link(id: &str, kind: &str) -> Value {
        json!({"browseEndpoint":{"browseId":id,"browseEndpointContextSupportedConfigs":
            {"browseEndpointContextMusicConfig":{"pageType":format!("MUSIC_PAGE_TYPE_{kind}")}}}})
    }

    fn row(second: Value, extra: Value) -> Value {
        let column =
            |t: Value| json!({"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":t}}});
        let mut r = json!({"playlistItemData":{"videoId":"abcdefghijk"},
            "flexColumns":[column(json!([{"text":"Track"}])),column(second)]});
        for (k, v) in extra.as_object().unwrap() {
            r[k] = v.clone();
        }
        json!({"musicResponsiveListItemRenderer":r})
    }

    #[test]
    fn lengths() {
        assert_eq!(clock("1:02:09"), Some(3729));
        for bad in ["1:60", "2026", ":30", "a:10"] {
            assert_eq!(clock(bad), None);
        }
    }

    #[test]
    fn linked_credits_and_explicit_badge() {
        let v = row(
            json!([{"text":"One","navigationEndpoint":link("UC1","ARTIST")},{"text":" & "},
                {"text":"Two","navigationEndpoint":link("UC2","ARTIST")},{"text":" • "},
                {"text":"LP","navigationEndpoint":link("MPREb_1","ALBUM")},{"text":" • "},{"text":"3:17"}]),
            json!({"badges":[{"musicInlineBadgeRenderer":{"icon":{"iconType":"MUSIC_EXPLICIT_BADGE"}}}]}),
        );
        let t = &songs(&v)[0];
        assert_eq!(t["artist"], "One, Two");
        assert_eq!(
            (&t["main_artist"], &t["artist_id"]),
            (&json!("One"), &json!("UC1"))
        );
        assert_eq!(
            (&t["album_title"], &t["album_id"]),
            (&json!("LP"), &json!("MPREb_1"))
        );
        assert_eq!((&t["len"], &t["explicit"]), (&json!(197), &json!(true)));
    }

    #[test]
    fn a_length_is_never_an_artist() {
        let v = row(
            json!([{"text":"Song • 5:23 • Artist • 9M plays"}]),
            json!({}),
        );
        assert_eq!(songs(&v)[0]["artist"], "Artist");
        let v = row(json!([{"text":"5:23"}]), json!({}));
        assert_eq!(songs(&v)[0]["artist"], "");
        // The app reads this as text. A null would reject the whole list.
        assert_eq!(songs(&v)[0]["main_artist"], "");
        assert_eq!(songs(&v)[0]["len"], 323);
    }

    #[test]
    fn guest_notes_are_dropped_for_lyrics() {
        assert_eq!(bare("Instant Crush (feat. Someone)"), "Instant Crush");
        assert_eq!(bare("É (Live)"), "É (Live)");
    }

    #[test]
    fn finds_the_first_match_in_page_order() {
        let v = json!({"a":[{"b":{"hit":1}},{"hit":2}],"c":{"hit":3}});
        assert_eq!(find(&v, "hit"), Some(&json!(1)));
        assert_eq!(find(&v["a"][1], "hit"), Some(&json!(2)));
        assert_eq!(find(&v, "none"), None);
    }

    #[test]
    fn unplayable_songs_are_left_out() {
        let v = row(
            json!([{"text":"A"}]),
            json!({"musicItemRendererDisplayPolicy":"MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT"}),
        );
        assert!(rows(&v, 9).is_empty());
    }

    #[test]
    fn shelves_keep_titles_and_limits() {
        let card = |id: &str, kind: &str| json!({"musicTwoRowItemRenderer":{"title":{"runs":[{"text":id}]},"navigationEndpoint":link(id,kind)}});
        let page = json!({"contents":[{"musicCarouselShelfRenderer":{
            "header":{"musicCarouselShelfBasicHeaderRenderer":{"title":{"runs":[{"text":"For you"}]}}},
            "contents":[card("VLPL1","PLAYLIST"),card("x","TRACK_CREDITS"),card("MPREb_1","ALBUM"),card("UC1","ARTIST")]}}]});
        let all = rows(&page, 2);
        assert_eq!(all.len(), 2);
        assert_eq!(
            (&all[0]["id"], &all[0]["section"]),
            (&json!("PL1"), &json!("For you"))
        );
        assert_eq!(all[1]["album"], true);
        assert_eq!(rows(&page, 9)[2]["artist_page"], true);
    }

    #[test]
    fn albums_fill_in_from_the_header() {
        let page = json!({"a":{"musicResponsiveHeaderRenderer":{"title":{"runs":[{"text":"LP"}]},
            "straplineTextOne":{"runs":[{"text":"Band","navigationEndpoint":link("UC1","ARTIST")}]},
            "thumbnail":{"thumbnails":[{"url":"small","width":60},{"url":"right","width":226},{"url":"big","width":544}]}}},
            "b":{"musicShelfRenderer":{"contents":[row(json!([]),json!({}))]}}});
        let t = &album(&page, "MPREb_1")[0];
        assert_eq!(
            (&t["artist"], &t["artist_id"]),
            (&json!("Band"), &json!("UC1"))
        );
        assert_eq!(
            (&t["art"], &t["album_title"]),
            (&json!("right"), &json!("LP"))
        );
        let top = front(&page);
        assert_eq!((&top["title"], &top["by"]), (&json!("LP"), &json!("Band")));
    }

    #[test]
    fn a_page_says_whose_it_is_and_from_when() {
        let head = json!({"title":{"runs":[{"text":"Mix"}]},
            "subtitle":{"runs":[{"text":"Playlist"},{"text":" • "},{"text":"2024"}]},
            "facepile":{"avatarStackViewModel":{"text":{"content":"Someone"}}}});
        let top = front(&json!({"x":[{"musicResponsiveHeaderRenderer":head}]}));
        assert_eq!(
            (&top["by"], &top["year"]),
            (&json!("Someone"), &json!("2024"))
        );
        assert_eq!(front(&json!({}))["title"], "");
    }

    #[test]
    fn an_artist_has_a_name_and_a_picture() {
        let picture = |url: &str| json!({"thumbnails":[{"url":url,"width":540}]});
        let title = json!({"runs":[{"text":"Band"}]});
        let large =
            json!({"musicImmersiveHeaderRenderer":{"title":title,"thumbnail":picture("a")}});
        let small = json!({"musicVisualHeaderRenderer":{"title":title,"thumbnail":picture("wide"),
            "foregroundThumbnail":picture("b")}});
        for (head, url) in [(large, "a"), (small, "b")] {
            let top = artist(&json!({"header":head}));
            assert_eq!((&top["title"], &top["art"]), (&json!("Band"), &json!(url)));
        }
        assert_eq!(artist(&json!({}))["title"], "");
    }

    #[test]
    fn mixed_results_start_with_the_best() {
        let shelf = |name: &str, row: Value| json!({"musicShelfRenderer":{"title":{"runs":[{"text":name}]},"contents":[row]}});
        let other = row(json!([{"text":"A"}]), json!({}));
        let talk = row(
            json!([{"text":"B"}]),
            json!({"playlistItemData":{"videoId":"ppppppppppp"}}),
        );
        let title =
            json!({"text":"Hit","navigationEndpoint":{"watchEndpoint":{"videoId":"zzzzzzzzzzz"}}});
        let page = json!([{"musicCardShelfRenderer":{"title":{"runs":[title]},
            "subtitle":{"runs":[{"text":"Song"},{"text":" • "},
                {"text":"Band","navigationEndpoint":link("UC1","ARTIST")},{"text":" • "},{"text":"3:01"}]}}},
            shelf("Songs", other.clone()), shelf("Videos", other), shelf("Episodes", talk)]);
        let all = results(&page);
        assert_eq!(all.len(), 2);
        assert_eq!(
            (&all[0]["id"], &all[0]["artist"], &all[0]["len"]),
            (&json!("zzzzzzzzzzz"), &json!("Band"), &json!(181))
        );
    }
}
