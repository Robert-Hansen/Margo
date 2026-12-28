//! Progressive, in-memory transport for media URLs issued by the service.
use margo_player_engine::id;
use reqwest::blocking::Client;
use serde_json::Value;
use std::{
    collections::VecDeque,
    io::{self, Read, Seek, SeekFrom},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::Duration,
};

type Result<T> = std::result::Result<T, &'static str>;
pub const UNSUPPORTED: &str = id!("player-unsupported");
/// Larger than any real song or mix. A wrong size is caught before memory is used.
const MAX: u64 = 4 << 30;
/// A download pauses this far ahead of the decoder and forgets what is this far
/// behind it. Ordinary songs fit whole, so moving inside them needs no network.
const AHEAD: u64 = 48 << 20;
const BEHIND: u64 = 8 << 20;
/// Waiting for this many missing bytes is quicker than a new request.
const NEAR: u64 = 128 << 10;

fn is_media(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|h| h.ends_with(".googlevideo.com"))
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
}

/// Whether a reason is about the song itself, so that another song may well play.
pub fn is_broken(reason: &str) -> bool {
    [UNSUPPORTED, FORMAT, SIGN_IN, UNAVAILABLE, ERROR, FORBIDDEN].contains(&reason)
}

/// Whether the network is away, so that the same song may play once it is back. An answer that
/// refuses the song is something else, and is never asked for again by itself.
pub fn is_away(reason: &str) -> bool {
    [LOST, UNREACHABLE].contains(&reason)
}

const UNREACHABLE: &str = id!("player-audio-unreachable");
const SIGN_IN: &str = id!("player-needs-sign-in");
/// YouTube takes the player for a robot. This is about the connection, not the song, so
/// more requests only make it last longer: nothing else is tried until the user asks.
pub const PAUSED: &str = id!("player-paused");
const UNAVAILABLE: &str = id!("player-unavailable");
const ERROR: &str = id!("player-error");
const FORBIDDEN: &str = id!("player-forbidden");

/// Media servers pass requests to each other. Nothing else may be redirected.
pub fn redirects() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|step| {
        let allowed = step.previous().len() <= 4
            && is_media(step.url())
            && step.previous().last().is_some_and(is_media);
        if allowed { step.follow() } else { step.stop() }
    })
}

pub fn select(response: &Value) -> Result<(reqwest::Url, u64)> {
    if response
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
        != Some("OK")
    {
        return Err(
            match response
                .pointer("/playabilityStatus/status")
                .and_then(Value::as_str)
            {
                Some("LOGIN_REQUIRED")
                    if response
                        .pointer("/playabilityStatus/reason")
                        .and_then(Value::as_str)
                        .is_some_and(|s| s.to_lowercase().contains("not a bot")) =>
                {
                    PAUSED
                }
                Some("LOGIN_REQUIRED") => SIGN_IN,
                Some("UNPLAYABLE")
                    if response
                        .pointer("/playabilityStatus/reason")
                        .and_then(Value::as_str)
                        .is_some_and(|s| s.to_lowercase().contains("reload")) =>
                {
                    id!("player-refresh")
                }
                Some("UNPLAYABLE") => UNAVAILABLE,
                Some("ERROR") => ERROR,
                _ => FORBIDDEN,
            },
        );
    }
    response
        .pointer("/streamingData/adaptiveFormats")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let mime = f["mimeType"].as_str()?;
            if mime.split(';').next()?.trim() != "audio/mp4"
                || (mime.contains("codecs=") && !mime.contains("mp4a.40.2\""))
                || !f["drmFamilies"].is_null()
                || !f["drmTrackType"].is_null()
            {
                return None;
            }
            let url = reqwest::Url::parse(f["url"].as_str()?).ok()?;
            if !is_media(&url) {
                return None;
            }
            let size = f["contentLength"].as_str()?.parse::<u64>().ok()?;
            if !(1..=MAX).contains(&size) {
                return None;
            }
            Some((f["bitrate"].as_u64().unwrap_or(0), url, size))
        })
        .max_by_key(|v| v.0)
        .map(|(_, url, size)| (url, size))
        .ok_or(UNSUPPORTED)
}

const CHUNK: u64 = 512 * 1024;
const RETRIES: u32 = 4;
const DECLINED: &str = id!("player-declined");

type Part = (Box<dyn Read + Send>, u64);

/// Joins ranges into one stream. `fetch` opens the part that starts at a byte and
/// returns where it ends.
struct Ranges<F> {
    fetch: F,
    size: u64,
    pos: u64,
    end: u64,
    part: Box<dyn Read + Send>,
}

fn request(
    http: &Client,
    url: &reqwest::Url,
    agent: &str,
    start: u64,
    length: u64,
    size: u64,
) -> Result<Part> {
    let end = (start + length).min(size);
    let response = http
        .get(url.clone())
        .header("User-Agent", agent)
        .header("Range", format!("bytes={start}-{}", end - 1))
        // A stalled connection is retried while buffered audio still plays.
        .timeout(std::time::Duration::from_secs(20))
        .send()
        .map_err(|_| UNREACHABLE)?;
    let limit = match response.status().as_u16() {
        200 if start == 0 => size,
        206 => {
            let expected = format!("bytes {start}-{}/{size}", end - 1);
            if response
                .headers()
                .get("content-range")
                .and_then(|v| v.to_str().ok())
                != Some(expected.as_str())
            {
                return Err(id!("player-wrong-range"));
            }
            end
        }
        403 | 410 => return Err(DECLINED),
        300..=399 => return Err(id!("player-unexpected-address")),
        500..=599 => return Err(id!("player-audio-busy")),
        _ => return Err(id!("player-audio-refused")),
    };
    if response
        .content_length()
        .is_some_and(|s| s != limit - start)
    {
        return Err(id!("player-wrong-length"));
    }
    Ok((Box::new(response), limit))
}

impl<F: FnMut(u64) -> Result<Part>> Read for Ranges<F> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos == self.size || out.is_empty() {
            return Ok(0);
        }
        let mut tries = 0;
        loop {
            let result = if self.pos == self.end {
                (self.fetch)(self.pos).map(|(part, end)| (self.part, self.end) = (part, end))
            } else {
                Ok(())
            };
            let problem = match result {
                Ok(()) => {
                    let max = out.len().min((self.end - self.pos) as usize);
                    match self.part.read(&mut out[..max]) {
                        Ok(n) if n > 0 => {
                            self.pos += n as u64;
                            return Ok(n);
                        }
                        _ => LOST,
                    }
                }
                Err(DECLINED) => return Err(io::Error::other(DECLINED)),
                Err(reason) => reason,
            };
            // Ask again from the first missing byte after a short network drop.
            tries += 1;
            if tries > RETRIES {
                return Err(io::Error::other(problem));
            }
            self.end = self.pos;
            thread::sleep(std::time::Duration::from_millis(200 << tries));
        }
    }
}

/// Whether YouTube stops this session's direct files early. It refuses requests that
/// end more than a little past 1 MiB, so only the last byte gives a sure answer.
pub fn is_limited(http: &Client, url: &reqwest::Url, size: u64, agent: &str) -> Result<bool> {
    match retry(|| request(http, url, agent, size - 1, 1, size)) {
        Ok(_) => Ok(false),
        Err(DECLINED) => Ok(true),
        Err(reason) => Err(reason),
    }
}

/// Asks up to three times. A refusal is an answer, a dropped connection is not.
fn retry<T>(mut ask: impl FnMut() -> Result<T>) -> Result<T> {
    for tries in 0..2 {
        match ask() {
            Err(reason) if reason != DECLINED => {
                thread::sleep(std::time::Duration::from_millis(150 << tries))
            }
            answer => return answer,
        }
    }
    ask()
}

fn playlist(http: &Client, url: reqwest::Url, agent: &str) -> Result<(reqwest::Url, String)> {
    let reply = http
        .get(url)
        .header("User-Agent", agent)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .map_err(|_| UNREACHABLE)?;
    if !reply.status().is_success() {
        return Err(DECLINED);
    }
    let base = reply.url().clone();
    let text = reply.text().map_err(|_| UNREACHABLE)?;
    Ok((base, text))
}

/// The address of the AAC-LC audio in a list of versions.
fn audio_version(base: &reqwest::Url, list: &str) -> Option<reqwest::Url> {
    let line = list.lines().find(|l| {
        l.starts_with("#EXT-X-MEDIA:") && l.contains("TYPE=AUDIO") && l.contains("GROUP-ID=\"234\"")
    })?;
    let link = line.split_once("URI=\"")?.1.split_once('"')?.0;
    base.join(link).ok().filter(is_media)
}

/// The segments of one version and their lengths in seconds, in order. Protected
/// audio is left alone.
fn segments(base: &reqwest::Url, list: &str) -> Option<Vec<(f64, reqwest::Url)>> {
    if !list.contains("#EXT-X-ENDLIST")
        || list
            .lines()
            .any(|l| l.starts_with("#EXT-X-KEY:") && !l.contains("METHOD=NONE"))
    {
        return None;
    }
    let (mut all, mut length) = (Vec::new(), 0.);
    for line in list.lines().map(str::trim) {
        if let Some(info) = line.strip_prefix("#EXTINF:") {
            length = info.split(',').next()?.trim().parse::<f64>().ok()?;
        } else if !line.is_empty() && !line.starts_with('#') {
            all.push((length, base.join(line).ok().filter(is_media)?));
        }
    }
    (!all.is_empty()).then_some(all)
}

/// Each segment opens with an ID3 tag, which would interrupt the audio frames.
fn without_tag(segment: &[u8]) -> &[u8] {
    match segment {
        [b'I', b'D', b'3', _, _, _, a, b, c, d, ..] => {
            let size = [a, b, c, d]
                .iter()
                .fold(0, |n, v| n << 7 | usize::from(**v & 127));
            segment.get(10 + size..).unwrap_or_default()
        }
        _ => segment,
    }
}

/// Joins segments into one stream. `fetch` loads the segment with this number, or
/// returns None after the last one.
struct Segments<F> {
    fetch: F,
    next: usize,
    part: io::Cursor<Vec<u8>>,
    /// Where each loaded segment begins in the joined stream.
    starts: Starts,
    total: u64,
}

type Starts = Arc<Mutex<Vec<(usize, u64)>>>;

impl<F: FnMut(usize) -> Option<Result<Vec<u8>>>> Read for Segments<F> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut tries = 0;
        loop {
            let n = self.part.read(out)?;
            if n > 0 || out.is_empty() {
                return Ok(n);
            }
            match (self.fetch)(self.next) {
                None => return Ok(0),
                Some(Ok(segment)) => {
                    let audio = without_tag(&segment).to_vec();
                    self.starts.lock().unwrap().push((self.next, self.total));
                    self.total += audio.len() as u64;
                    self.part = io::Cursor::new(audio);
                    self.next += 1;
                    tries = 0;
                }
                Some(Err(reason)) => {
                    tries += 1;
                    if reason == DECLINED || tries > RETRIES {
                        return Err(io::Error::other(reason));
                    }
                    thread::sleep(std::time::Duration::from_millis(200 << tries));
                }
            }
        }
    }
}

/// What one download has loaded. `base` is the stream position of the first byte.
#[derive(Default)]
struct Buffer {
    bytes: VecDeque<u8>,
    base: u64,
    /// Where the decoder is.
    reader: u64,
    finished: bool,
    problem: Option<String>,
}

impl Buffer {
    fn end(&self) -> u64 {
        self.base + self.bytes.len() as u64
    }
}

type Shared = Arc<(Mutex<Buffer>, Condvar)>;

/// Load `reader` in the background. It stops once nobody holds the result.
fn download(mut reader: impl Read + Send + 'static, base: u64) -> Shared {
    let data = Shared::default();
    {
        let mut state = data.0.lock().unwrap();
        (state.base, state.reader) = (base, base);
    }
    let shared = Arc::downgrade(&data);
    thread::spawn(move || {
        let mut block = vec![0; 32768];
        loop {
            loop {
                let Some(data) = shared.upgrade() else { return };
                let state = data.0.lock().unwrap();
                if state.end() < state.reader + AHEAD {
                    break;
                }
                drop(state);
                drop(data);
                thread::sleep(Duration::from_millis(250));
            }
            let (count, problem) = match reader.read(&mut block) {
                Ok(n) => (n, None),
                Err(e) => (0, Some(e.to_string())),
            };
            let Some(data) = shared.upgrade() else { return };
            let (state, wake) = &*data;
            let mut state = state.lock().unwrap();
            state.bytes.extend(&block[..count]);
            if state.bytes.len() as u64 > AHEAD + 2 * BEHIND {
                let old = state.reader.saturating_sub(BEHIND + state.base) as usize;
                let old = old.min(state.bytes.len());
                state.bytes.drain(..old);
                state.base += old as u64;
            }
            state.finished = count == 0;
            state.problem = problem;
            wake.notify_all();
            if state.finished {
                return;
            }
        }
    });
    data
}

/// Reads a download from one point on. The decoder never needs to go back.
pub struct Stream {
    head: io::Cursor<Vec<u8>>,
    data: Shared,
    offset: u64,
}

impl Read for Stream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let n = self.head.read(out)?;
        if n > 0 || out.is_empty() {
            return Ok(n);
        }
        let (lock, wake) = &*self.data;
        let mut buf = wake
            .wait_while(lock.lock().unwrap(), |b| {
                !b.finished && b.end() <= self.offset
            })
            .unwrap();
        let Some(start) = self.offset.checked_sub(buf.base) else {
            return Err(io::Error::other("This part is no longer loaded."));
        };
        if self.offset >= buf.end() {
            return match &buf.problem {
                Some(problem) => Err(io::Error::other(problem.clone())),
                None => Ok(0),
            };
        }
        let (front, back) = buf.bytes.as_slices();
        let start = start as usize;
        let part = if start < front.len() {
            &front[start..]
        } else {
            &back[start - front.len()..]
        };
        let n = out.len().min(part.len());
        out[..n].copy_from_slice(&part[..n]);
        self.offset += n as u64;
        buf.reader = self.offset;
        Ok(n)
    }
}

/// The decoder asks for this, but is told that it cannot seek.
impl Seek for Stream {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// Where an MP4 file's audio parts are.
struct Index {
    /// Everything before the audio, which every decoder needs first.
    head: usize,
    /// Start in milliseconds and position in the file.
    parts: Vec<(u64, u64)>,
    length: Option<u64>,
}

/// Read the index at the front of a file. None means that more bytes are needed.
fn index(data: &[u8]) -> Option<Index> {
    let number = |at: usize, n: usize| {
        let bytes = data.get(at..at + n)?;
        Some(bytes.iter().fold(0u64, |v, b| v << 8 | u64::from(*b)))
    };
    let mut at = 0;
    loop {
        let kind = data.get(at + 4..at + 8)?;
        let (size, header) = match number(at, 4)? {
            1 => (number(at + 8, 8)?, 16),
            n => (n, 8),
        };
        let whole = Index {
            head: at,
            parts: vec![(0, at as u64)],
            length: None,
        };
        if matches!(kind, b"moof" | b"mdat") || size < header {
            return Some(whole);
        }
        let end = at.checked_add(usize::try_from(size).ok()?)?;
        if kind == b"sidx" {
            data.get(..end)?;
            let body = at + header as usize;
            let scale = number(body + 8, 4)?.max(1);
            let wide = if data[body] == 0 { 4 } else { 8 };
            let first = body + 12 + 2 * wide;
            let mut position = end as u64 + number(first - wide, wide)?;
            let head = usize::try_from(position).ok()?;
            let (mut parts, mut time) = (Vec::new(), 0);
            for n in 0..number(first + 2, 2)? as usize {
                let entry = first + 4 + 12 * n;
                parts.push((time * 1000 / scale, position));
                position += number(entry, 4)? & 0x7fff_ffff;
                time += number(entry + 4, 4)?;
            }
            if parts.is_empty() {
                return Some(whole);
            }
            return Some(Index {
                head,
                parts,
                length: Some(time * 1000 / scale),
            });
        }
        at = end;
    }
}

enum Origin {
    File {
        url: reqwest::Url,
        size: u64,
        head: Vec<u8>,
    },
    List(Arc<Vec<reqwest::Url>>),
}

struct Loaded {
    data: Shared,
    starts: Starts,
}

/// A song that can start playing at any point.
pub struct Song {
    http: Client,
    agent: &'static str,
    origin: Origin,
    /// Start in milliseconds, and the byte or segment number that holds it.
    parts: Vec<(u64, u64)>,
    pub length: Option<u64>,
    /// How far YouTube measured it above its volume target.
    pub loudness: Option<f64>,
    loaded: Mutex<Loaded>,
}

impl Song {
    /// Open the segmented version of a song, which has no early stop.
    pub fn segmented(http: &Client, reply: &Value, agent: &'static str) -> Result<Self> {
        let master = reply
            .pointer("/streamingData/hlsManifestUrl")
            .and_then(Value::as_str)
            .and_then(|u| reqwest::Url::parse(u).ok())
            .filter(is_media)
            .ok_or(DECLINED)?;
        let (base, list) = retry(|| playlist(http, master.clone(), agent))?;
        let version = audio_version(&base, &list).ok_or(UNSUPPORTED)?;
        let (base, list) = retry(|| playlist(http, version.clone(), agent))?;
        let (mut parts, mut urls, mut time) = (vec![], vec![], 0.);
        for (n, (seconds, url)) in segments(&base, &list)
            .ok_or(UNSUPPORTED)?
            .into_iter()
            .enumerate()
        {
            parts.push(((time * 1000.) as u64, n as u64));
            urls.push(url);
            time += seconds;
        }
        let urls = Arc::new(urls);
        // Load the first one here, so a refusal shows up before playback starts.
        let loaded = load_segments(http, &urls, agent, 0)?;
        Ok(Self {
            http: http.clone(),
            agent,
            origin: Origin::List(urls),
            parts,
            length: Some((time * 1000.) as u64).filter(|n| *n > 0),
            loudness: None,
            loaded: Mutex::new(loaded),
        })
    }

    pub fn open(http: &Client, url: reqwest::Url, size: u64, agent: &'static str) -> Result<Self> {
        if !(1..=MAX).contains(&size) {
            return Err(UNSUPPORTED);
        }
        let loaded = load_file(http, &url, size, agent, 0)?;
        let (head, index) = read_index(&loaded.data)?;
        Ok(Self {
            http: http.clone(),
            agent,
            origin: Origin::File { url, size, head },
            parts: index.parts,
            length: index.length,
            loudness: None,
            loaded: Mutex::new(loaded),
        })
    }

    /// A stream that begins at or before `ms`, and how much of it to leave out.
    fn stream(&self, ms: u64) -> Result<(Stream, u64)> {
        let n = self.parts.partition_point(|p| p.0 <= ms).max(1) - 1;
        let (from, key) = self.parts[n];
        let mut loaded = self.loaded.lock().unwrap();
        let find = |loaded: &Loaded| {
            let mut buf = loaded.data.0.lock().unwrap();
            let offset = match &self.origin {
                Origin::File { .. } => key,
                Origin::List(_) => {
                    let starts = loaded.starts.lock().unwrap();
                    starts.iter().find(|s| s.0 as u64 == key)?.1
                }
            };
            let near = if buf.finished { 0 } else { NEAR };
            let reach = buf.end() + near;
            (buf.base <= offset && offset < reach.max(buf.base + 1)).then(|| {
                buf.reader = offset;
                offset
            })
        };
        let offset = if let Some(offset) = find(&loaded) {
            offset
        } else {
            *loaded = match &self.origin {
                Origin::File { url, size, .. } => {
                    load_file(&self.http, url, *size, self.agent, key)?
                }
                Origin::List(urls) => load_segments(&self.http, urls, self.agent, key as usize)?,
            };
            match &self.origin {
                Origin::File { .. } => key,
                Origin::List(_) => 0,
            }
        };
        let head = match &self.origin {
            Origin::File { head, .. } => head.clone(),
            Origin::List(_) => vec![],
        };
        let stream = Stream {
            head: io::Cursor::new(head),
            data: loaded.data.clone(),
            offset,
        };
        Ok((stream, ms - from))
    }

    /// Decode from `ms` on. This waits for the network, so it needs its own thread.
    pub fn decode(&self, ms: u64) -> Result<Audio> {
        let (stream, skip) = self.stream(ms)?;
        let hint = match self.origin {
            Origin::File { .. } => "m4a",
            Origin::List(_) => "aac",
        };
        let failed = |_| {
            // A lost connection looks like a broken file to the decoder.
            match self.problem() {
                Some(p) if p == DECLINED => DECLINED,
                Some(_) => LOST,
                None => FORMAT,
            }
        };
        let mut audio = rodio::Decoder::builder()
            .with_data(io::BufReader::new(stream))
            .with_hint(hint)
            .with_seekable(false)
            .build()
            .map_err(failed)?;
        use rodio::Source;

        let samples = skip * u64::from(audio.sample_rate()) / 1000 * u64::from(audio.channels());
        for _ in 0..samples {
            if audio.next().is_none() {
                break;
            }
        }
        Ok(audio)
    }

    /// Why the transfer stopped early, if it did.
    pub fn problem(&self) -> Option<String> {
        let loaded = self.loaded.lock().unwrap();
        let state = loaded.data.0.lock().unwrap();
        state.problem.clone()
    }
}

pub type Audio = rodio::Decoder<io::BufReader<Stream>>;
pub const LOST: &str = id!("player-lost");
pub const FORMAT: &str = id!("player-format");

/// Wait for enough of a file to find its parts.
fn read_index(data: &Shared) -> Result<(Vec<u8>, Index)> {
    const LIMIT: usize = 4 << 20;
    let (lock, wake) = &**data;
    let mut state = lock.lock().unwrap();
    loop {
        let bytes = state.bytes.make_contiguous();
        if let Some(found) = index(bytes)
            && let Some(head) = bytes.get(..found.head)
        {
            return Ok((head.to_vec(), found));
        }
        if state.finished || state.bytes.len() > LIMIT {
            return Err(match &state.problem {
                Some(p) if p == DECLINED => DECLINED,
                Some(_) => LOST,
                None => FORMAT,
            });
        }
        state = wake.wait(state).unwrap();
    }
}

fn load_file(
    http: &Client,
    url: &reqwest::Url,
    size: u64,
    agent: &'static str,
    from: u64,
) -> Result<Loaded> {
    let (http, url) = (http.clone(), url.clone());
    Ok(Loaded {
        data: ranges(size, from, move |start| {
            request(&http, &url, agent, start, CHUNK, size)
        })?,
        starts: Starts::default(),
    })
}

fn ranges(
    size: u64,
    from: u64,
    mut fetch: impl FnMut(u64) -> Result<Part> + Send + 'static,
) -> Result<Shared> {
    let (part, end) = retry(|| fetch(from))?;
    let reader = Ranges {
        fetch,
        size,
        pos: from,
        end,
        part,
    };
    Ok(download(reader, from))
}

fn load_segments(
    http: &Client,
    urls: &Arc<Vec<reqwest::Url>>,
    agent: &'static str,
    from: usize,
) -> Result<Loaded> {
    let (http, urls) = (http.clone(), urls.clone());
    let fetch = move |n: usize| {
        let url = urls.get(n)?.clone();
        let load = || -> Result<Vec<u8>> {
            let reply = http
                .get(url)
                .header("User-Agent", agent)
                .timeout(Duration::from_secs(20))
                .send()
                .map_err(|_| UNREACHABLE)?;
            match reply.status().as_u16() {
                200 => (),
                403 | 410 => return Err(DECLINED),
                _ => return Err(id!("player-audio-busy")),
            }
            let bytes = reply.bytes().map_err(|_| LOST)?;
            Ok(bytes.to_vec())
        };
        Some(load())
    };
    let first = retry(|| fetch(from).unwrap_or(Err(UNSUPPORTED)))?;
    let audio = without_tag(&first).to_vec();
    let starts: Starts = Arc::new(Mutex::new(vec![(from, 0)]));
    let reader = Segments {
        fetch,
        next: from + 1,
        total: audio.len() as u64,
        part: io::Cursor::new(audio),
        starts: starts.clone(),
    };
    Ok(Loaded {
        data: download(reader, 0),
        starts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(data: &Shared, head: &[u8], offset: u64) -> Stream {
        Stream {
            head: io::Cursor::new(head.to_vec()),
            data: data.clone(),
            offset,
        }
    }

    #[test]
    fn a_view_puts_the_head_in_front() {
        let data = download(&b"abcdefgh"[..], 100);
        let mut out = String::new();
        view(&data, b"head-", 105).read_to_string(&mut out).unwrap();
        assert_eq!(out, "head-fgh");
        // Parts from before this download cannot be read.
        assert!(view(&data, b"", 99).read(&mut [0; 3]).is_err());
    }

    #[test]
    fn long_downloads_wait_for_the_decoder_and_forget_what_was_heard() {
        let total = AHEAD + 5 * BEHIND;
        let data = download(io::repeat(7).take(total), 0);
        let settled = || {
            let mut last = 0;
            for _ in 0..200 {
                let end = data.0.lock().unwrap().end();
                if end == last && end >= AHEAD {
                    break;
                }
                last = end;
                thread::sleep(Duration::from_millis(40));
            }
            last
        };
        assert!((AHEAD..AHEAD + 65536).contains(&settled()));
        let mut stream = view(&data, b"", 0);
        let read = io::copy(&mut stream, &mut io::sink()).unwrap();
        assert_eq!(read, total);
        let state = data.0.lock().unwrap();
        assert!(state.base > 0 && state.bytes.len() as u64 <= AHEAD + 2 * BEHIND + 32768);
    }

    #[test]
    fn finds_the_parts_of_a_file() {
        let make = |kind: &[u8], body: &[u8]| {
            [&(body.len() as u32 + 8).to_be_bytes()[..], kind, body].concat()
        };
        let mut body = vec![0; 8];
        for n in [1000u32, 0, 4, 2] {
            body.extend(n.to_be_bytes()); // scale, time, gap, count
        }
        for n in [50u32, 9500, 0, 70, 4000, 0] {
            body.extend(n.to_be_bytes());
        }
        let front = [make(b"ftyp", b"abcd"), make(b"moov", b"xy")].concat();
        let file = [front.clone(), make(b"sidx", &body), vec![0; 4]].concat();
        let start = file.len() as u64;
        let found = index(&file).unwrap();
        assert_eq!(found.head as u64, start);
        assert_eq!(found.parts, [(0, start), (9500, start + 50)]);
        assert_eq!(found.length, Some(13500));
        assert!(index(&file[..front.len() + 30]).is_none());
        // Without an index the audio still plays from the front.
        let plain = [front.clone(), make(b"moof", b"")].concat();
        assert_eq!(index(&plain).unwrap().parts, [(0, front.len() as u64)]);
    }

    #[test]
    fn picks_plain_aac_and_reports_refusals() {
        let mut reply = serde_json::json!({"playabilityStatus":{"status":"LOGIN_REQUIRED"}});
        assert_eq!(select(&reply).unwrap_err(), SIGN_IN);
        assert!(is_broken(SIGN_IN), "another song may play");
        reply["playabilityStatus"]["reason"] = "Sign in to confirm you\u{2019}re not a bot".into();
        assert_eq!(select(&reply).unwrap_err(), PAUSED);
        assert!(!is_broken(PAUSED), "the queue must not run on");
        assert!(!is_away(PAUSED), "only the user may ask again");
        reply["playabilityStatus"]["status"] = "OK".into();
        assert_eq!(select(&reply).unwrap_err(), UNSUPPORTED);
        reply["streamingData"] = serde_json::json!({"adaptiveFormats":[
            {"url":"https://r1.googlevideo.com/audio","mimeType":"audio/mp4; codecs=\"mp4a.40.2\"","contentLength":"900"},
            {"url":"https://r1.googlevideo.com/other","mimeType":"audio/mp4; codecs=\"mp4a.40.5\"","contentLength":"720","bitrate":500000}
        ]});
        assert_eq!(select(&reply).unwrap().1, 900);
    }

    /// Reads a song whose second part breaks off halfway once.
    fn fetch(refuse_from: u64) -> (bool, Option<String>) {
        let data: Vec<u8> = (0..CHUNK * 3 + 99).map(|n| (n % 251) as u8).collect();
        let (source, size) = (data.clone(), data.len() as u64);
        let mut broke = false;
        let shared = ranges(size, 0, move |start| {
            if start >= refuse_from {
                return Err(DECLINED);
            }
            let end = (start + CHUNK).min(size);
            let breaks = start > 0 && !std::mem::replace(&mut broke, true);
            let stop = if breaks { start + CHUNK / 2 } else { end };
            let part = source[start as usize..stop as usize].to_vec();
            Ok((Box::new(io::Cursor::new(part)), end))
        })
        .unwrap();
        let mut out = Vec::new();
        let complete = view(&shared, b"", 0).read_to_end(&mut out).is_ok() && out == data;
        let problem = shared.0.lock().unwrap().problem.clone();
        (complete, problem)
    }

    #[test]
    fn dropped_connection_continues_where_it_stopped() {
        assert_eq!(fetch(u64::MAX), (true, None));
    }

    #[test]
    fn refusal_midway_is_named() {
        assert_eq!(fetch(CHUNK), (false, Some(DECLINED.into())));
    }

    #[test]
    fn segments_join_without_their_tags() {
        // A tag of 3 bytes in front of the audio.
        let tagged = |audio: &[u8]| [&b"ID3\x03\0\0\0\0\0\x03xyz"[..], audio].concat();
        let run = |refuse: bool| {
            let mut dropped = false;
            let starts = Starts::default();
            let reader = Segments {
                fetch: move |n| match n {
                    0 => Some(Ok(tagged(b"abc"))),
                    1 if refuse => Some(Err(DECLINED)),
                    1 if !std::mem::replace(&mut dropped, true) => Some(Err("lost")),
                    1 => Some(Ok(tagged(b"def"))),
                    _ => None,
                },
                next: 0,
                part: io::Cursor::default(),
                starts: starts.clone(),
                total: 0,
            };
            let data = download(reader, 0);
            let mut out = Vec::new();
            let complete = view(&data, b"", 0).read_to_end(&mut out).is_ok();
            assert_eq!(starts.lock().unwrap()[0], (0, 0));
            assert!(refuse || starts.lock().unwrap()[1] == (1, 3));
            let problem = data.0.lock().unwrap().problem.clone();
            (complete, out, problem)
        };
        assert_eq!(run(false), (true, b"abcdef".to_vec(), None));
        assert_eq!(run(true), (false, b"abc".to_vec(), Some(DECLINED.into())));
        assert_eq!(without_tag(b"ID3\x03\0\0\0\0\x7f\x7f"), b"");
    }

    #[test]
    fn only_dropped_connections_are_retried() {
        let count = |answers: [Result<()>; 3]| {
            let mut asked = 0;
            let result = retry(|| {
                asked += 1;
                answers[asked - 1]
            });
            (asked, result)
        };
        assert_eq!(count([Err("lost"), Err("lost"), Ok(())]), (3, Ok(())));
        assert_eq!(count([Err("lost"); 3]), (3, Err("lost")));
        assert_eq!(count([Err(DECLINED); 3]), (1, Err(DECLINED)));
    }

    #[test]
    fn reads_segment_lists() {
        let base = reqwest::Url::parse("https://manifest.googlevideo.com/a/b").unwrap();
        let list = "#EXTM3U\n#EXT-X-MEDIA:URI=\"https://m.googlevideo.com/low\",TYPE=AUDIO,GROUP-ID=\"233\"\n#EXT-X-MEDIA:URI=\"https://m.googlevideo.com/high\",TYPE=AUDIO,GROUP-ID=\"234\"";
        assert_eq!(audio_version(&base, list).unwrap().path(), "/high");
        let list =
            "#EXTM3U\n#EXTINF:7,\nhttps://r1.googlevideo.com/0\n#EXTINF:7,\n1\n#EXT-X-ENDLIST\n";
        let found = segments(&base, list).unwrap();
        assert_eq!((found.len(), found[1].0), (2, 7.));
        // Protected, unfinished and foreign lists are refused.
        assert!(segments(&base, &format!("#EXT-X-KEY:METHOD=AES-128\n{list}")).is_none());
        assert!(segments(&base, &list.replace("#EXT-X-ENDLIST", "")).is_none());
        assert!(segments(&base, &list.replace("r1.googlevideo.com", "example.com")).is_none());
    }

    #[test]
    fn only_service_media() {
        let mut r = serde_json::json!({"playabilityStatus":{"status":"OK"},"streamingData":{"adaptiveFormats":[{"url":"https://r1.googlevideo.com/audio","mimeType":"audio/mp4","contentLength":"900"}]}});
        assert!(select(&r).is_ok());
        for url in [
            "http://r1.googlevideo.com/",
            "https://googlevideo.com.fake.org/",
            "https://localhost/",
        ] {
            r["streamingData"]["adaptiveFormats"][0]["url"] = url.into();
            assert!(select(&r).is_err());
        }
    }
}
