pub use margo_services_feeds::work::*;

use super::*;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Stands in for a calendar widget, for what happens by itself before a meeting.
const SPARE: u64 = u64::MAX;
/// So many are asked at the same time.
const MOST: usize = 3;

#[derive(Default, Clone)]
pub struct Work {
    pub profile: u64,
    pub entries: Arc<Mutex<HashMap<u64, Entry>>>,
    /// The address for calendar widgets without one of their own.
    pub calendar: Arc<Mutex<String>>,
    /// The widgets that somebody can see.
    pub view: Arc<Mutex<Vec<u64>>>,
}

impl Work {
    pub fn watchlist(&self, id: u64) -> (Vec<String>, u8) {
        let (source, mode) = self.config(id).unwrap_or_default();
        (
            source
                .split(',')
                .filter(|v| valid_symbol(v))
                .take(8)
                .map(String::from)
                .collect(),
            mode.min(3),
        )
    }

    pub fn current(&self, id: u64) -> String {
        let entries = self.entries.lock().unwrap();
        let Some(v) = entries.get(&id) else {
            return String::new();
        };
        v.source.split(',').nth(v.index).unwrap_or_default().into()
    }
}

impl Work {
    pub fn load(profile: u64, layouts: &layout::Layouts) -> Self {
        let w = Self {
            profile,
            ..Default::default()
        };
        if profiles::stored()
            && let Some(cfg) = profiles::json::<Config>(profile, PATH)
        {
            w.restore(layouts, &cfg);
        }
        if profiles::stored() {
            w.share_calendar(layouts, links::calendar())
        }
        w
    }

    /// Use the shared address. Before there was one, the first widget with an address
    /// gives it, so that nobody has to enter it again.
    pub fn share_calendar(&self, layouts: &layout::Layouts, saved: Option<String>) {
        let mut entries = self.entries.lock().unwrap();
        let ids = layouts
            .iter()
            .flatten()
            .filter(|r| r.kind == calendar::KIND);
        let ids: Vec<u64> = ids.map(|r| r.id).collect();
        let address = saved.unwrap_or_else(|| {
            let mut own = ids.iter().filter_map(|id| entries.get(id));
            let found = own.find(|e| !e.source.is_empty());
            let found = found.map_or_default(|e| e.source.clone());
            if !found.is_empty() {
                links::remember("calendar", found.as_str());
            }
            found
        });
        for id in ids {
            if let Some(e) = entries.get_mut(&id).filter(|e| e.source == address) {
                e.source.clear()
            }
        }
        *self.calendar.lock().unwrap() = address
    }

    pub fn calendar(&self) -> String {
        self.calendar.lock().unwrap().clone()
    }

    /// Why the shared calendar cannot be read, when a widget tried.
    pub fn calendar_fault(&self, layouts: &layout::Layouts) -> Option<&'static str> {
        let entries = self.entries.lock().unwrap();
        let mut all = layouts
            .iter()
            .flatten()
            .filter(|r| r.kind == calendar::KIND);
        all.find_map(|r| {
            let shared = entries.get(&r.id).filter(|e| e.source.is_empty())?;
            shared.error
        })
    }

    pub fn set_calendar(&self, address: &str) {
        *self.calendar.lock().unwrap() = address.into();
        // Widgets that use it start again with the new one.
        for e in self.entries.lock().unwrap().values_mut() {
            if e.source.is_empty() {
                *e = Entry {
                    checked: e.checked,
                    ..Default::default()
                }
            }
        }
    }

    pub fn restore(&self, layouts: &layout::Layouts, cfg: &Config) {
        for r in layouts.iter().flatten().filter(|r| r.id != 0) {
            if let Some((source, checked)) = cfg.get(&r.id) {
                self.set(r.id, source.clone(), *checked)
            }
        }
    }

    /// Everything that was downloaded for a widget, and its choice.
    pub fn readings(&self, id: u64) -> Option<(Vec<(String, String, String)>, u8)> {
        let entries = self.entries.lock().unwrap();
        entries.get(&id).map(|e| (e.readings.clone(), e.checked))
    }

    pub fn put_readings(&self, id: u64, rows: Vec<(String, String, String)>) {
        let mut entries = self.entries.lock().unwrap();
        let e = entries.entry(id).or_default();
        e.source = "https://example.com/a.ics".into();
        e.got = Local::now().timestamp();
        e.readings = rows
    }

    /// Change only the choice, and keep what was downloaded.
    pub fn keep(&self, id: u64, source: String, checked: u8) {
        let mut entries = self.entries.lock().unwrap();
        let e = entries.entry(id).or_default();
        e.source = source;
        e.checked = checked
    }

    pub fn config(&self, id: u64) -> Option<(String, u8)> {
        self.entries
            .lock()
            .unwrap()
            .get(&id)
            .map(|v| (v.source.clone(), v.checked))
    }

    pub fn set(&self, id: u64, source: String, checked: u8) {
        self.entries.lock().unwrap().insert(
            id,
            Entry {
                source,
                checked,
                ..Default::default()
            },
        );
    }

    /// Fills a widget by hand, for films. Nothing is asked from the web.
    #[cfg(debug_assertions)]
    pub fn show(&self, id: u64, source: &str, readings: Vec<Reading>) {
        let now = Local::now().timestamp();
        self.entries.lock().unwrap().insert(
            id,
            Entry {
                source: source.into(),
                readings,
                asked: now,
                got: now,
                ..Default::default()
            },
        );
    }

    pub fn remove(&self, id: u64) {
        self.entries.lock().unwrap().remove(&id);
    }

    pub fn copy(&self, from: u64, to: u64) {
        if let Some((source, checked)) = self.config(from) {
            self.set(to, source, checked)
        }
    }

    pub fn save(&self) -> bool {
        if !profiles::stored() {
            return true;
        }
        let entries = self.entries.lock().unwrap();
        let data: Config = entries
            .iter()
            .filter(|(id, _)| **id != SPARE)
            .map(|(&id, e)| (id, (e.source.clone(), e.checked)))
            .collect();
        if data.is_empty() {
            return true;
        }
        serde_json::to_vec(&data).is_ok_and(|b| profiles::write(self.profile, PATH, &b).is_ok())
    }

    /// Whether a calendar widget has an address of its own.
    pub fn own_calendar(&self, layouts: &layout::Layouts) -> bool {
        let entries = self.entries.lock().unwrap();
        let mut all = layouts.iter().flatten();
        all.any(|r| {
            let own = entries.get(&r.id).is_some_and(|e| !e.source.is_empty());
            r.kind == calendar::KIND && own
        })
    }

    /// The minutes to the beginning and end of each meeting in all calendars. None before one
    /// of them was read.
    pub fn meetings(&self, layouts: &layout::Layouts, now: i64) -> Option<Vec<[f32; 2]>> {
        let entries = self.entries.lock().unwrap();
        let all = layouts.iter().flatten();
        let all = all.filter(|r| r.kind == calendar::KIND).map(|r| r.id);
        let mut known = false;
        let mut found = Vec::new();
        for e in all.chain([SPARE]).filter_map(|id| entries.get(&id)) {
            known |= e.got > 0;
            for (_, start, more) in &e.readings {
                let mut more = more.split('|');
                let end = more.next().and_then(|end| end.parse::<i64>().ok());
                let whole_day = more.next() == Some("1");
                if let (Ok(start), Some(end), false) = (start.parse::<i64>(), end, whole_day) {
                    found.push([start, end].map(|at| (at - now) as f32 / 60.))
                }
            }
        }
        known.then_some(found)
    }

    /// Asks for what is old. `meetings` says whether something waits for one.
    pub fn tick(&self, layouts: &layout::Layouts, meetings: bool) {
        if cfg!(any(test, feature = "testing")) {
            return;
        }
        for job in self.plan(layouts, meetings, Local::now().timestamp()) {
            let work = self.clone();
            std::thread::spawn(move || {
                let result = if job.kind == kinds::STOCK {
                    prices(&job.source, &job.old)
                } else {
                    ask_for(job.kind, &job.source)
                };
                work.take(&job, &result, Local::now().timestamp())
            });
        }
    }

    /// What to ask for now. Widgets with the same source share one answer.
    fn plan(&self, layouts: &layout::Layouts, meetings: bool, now: i64) -> Vec<Job> {
        let shared = self.calendar();
        let view = self.view.lock().unwrap();
        let mut entries = self.entries.lock().unwrap();
        let mut spare = layout::rect(calendar::KIND, 0, 0, 1, 1);
        spare.id = SPARE;
        let all = layouts.iter().flatten().filter(|r| fetches(r.kind));
        let mut jobs: Vec<Job> = Vec::new();
        for r in all.chain(meetings.then_some(&spare)) {
            let e = entries.entry(r.id).or_insert_with(|| Entry {
                source: spec(r.kind).2.into(),
                ..Default::default()
            });
            // A meeting is announced whatever the screen shows.
            let wanted = r.kind == calendar::KIND || view.contains(&r.id);
            if r.kind == kinds::STOCK && wanted {
                e.rotate(Instant::now())
            }
            let source = address(e, r.kind, &shared);
            if source.is_empty() {
                continue;
            }
            let due = wanted && e.due(cadence(r.kind)[r.mode.min(2) as usize], now);
            let same = |job: &&mut Job| job.kind == r.kind && job.source == source;
            if let Some(job) = jobs.iter_mut().find(same) {
                job.widgets.push(r.id);
                job.due |= due;
                job.busy |= e.busy;
                continue;
            }
            jobs.push(Job {
                kind: r.kind,
                source: source.into(),
                widgets: vec![r.id],
                old: e.readings.clone(),
                due,
                busy: e.busy,
            })
        }
        let running = jobs.iter().filter(|job| job.busy).count();
        jobs.retain(|job| job.due && !job.busy);
        jobs.truncate(MOST.saturating_sub(running));
        for id in jobs.iter().flat_map(|job| &job.widgets) {
            if let Some(e) = entries.get_mut(id) {
                e.busy = true;
                e.asked = now
            }
        }
        jobs
    }

    fn take(&self, job: &Job, result: &ResultData<Fault>, now: i64) {
        let shared = self.calendar();
        let mut entries = self.entries.lock().unwrap();
        for id in &job.widgets {
            // Somebody may have chosen another source meanwhile.
            if let Some(e) = entries
                .get_mut(id)
                .filter(|e| address(e, job.kind, &shared) == job.source)
            {
                e.receive(result.clone(), now)
            }
        }
    }
}

/// The address of a widget. Calendars without one of their own use the shared one.
fn address<'a>(e: &'a Entry, kind: usize, shared: &'a str) -> &'a str {
    if kind == calendar::KIND && e.source.is_empty() {
        shared
    } else {
        &e.source
    }
}

/// Something to ask for, and the widgets that show it.
struct Job {
    kind: usize,
    source: String,
    widgets: Vec<u64>,
    old: Vec<Reading>,
    due: bool,
    busy: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_calendar_becomes_the_shared_one() {
        let w = Work::default();
        let ids = [0, 10, 20].map(|x| layout::placed(calendar::KIND, x, 0, 10, 6));
        for (r, address) in ids.iter().zip(["webcal://a.com/x", "https://b.com/y", ""]) {
            w.set(r.id, address.into(), 3)
        }
        let layouts = vec![ids.to_vec()];
        w.share_calendar(&layouts, None);
        assert_eq!(w.calendar(), "webcal://a.com/x");
        // The first widget now follows the shared one, the second keeps its own.
        let own = ids.each_ref().map(|r| w.config(r.id).unwrap());
        assert_eq!(own[0], (String::new(), 3));
        assert_eq!(own[1].0, "https://b.com/y");
        // A calendar that was removed does not come back from a widget.
        w.share_calendar(&layouts, Some(String::new()));
        assert_eq!(w.calendar(), "");
    }

    /// Two widgets with one source, and one with another on the next screen.
    fn screens(work: &Work) -> (layout::Layouts, [u64; 3]) {
        let all = [0, 10, 20].map(|x| layout::placed(kinds::CI, x, 0, 10, 6));
        for (r, source) in all.iter().zip(["a/b", "a/b", "c/d"]) {
            work.set(r.id, source.into(), 0)
        }
        let ids = all.each_ref().map(|r| r.id);
        (vec![all[..2].to_vec(), all[2..].to_vec()], ids)
    }

    #[test]
    fn one_answer_serves_all_widgets_with_its_source() {
        const NOW: i64 = 1_000_000;
        let work = Work::default();
        let (layouts, ids) = screens(&work);
        let plan = |now| work.plan(&layouts, false, now);
        // Nobody sees them.
        assert!(plan(NOW).is_empty());
        *work.view.lock().unwrap() = ids[..2].to_vec();
        let jobs = plan(NOW);
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].widgets, ids[..2]);
        assert!(plan(NOW + 9000).is_empty());
        // One of them changed its source while the answer was on its way.
        work.set(ids[1], "e/f".into(), 0);
        let row = ("Test".to_owned(), "Passed".to_owned(), String::new());
        work.take(&jobs[0], &Ok(vec![row]), NOW);
        let count = |id| work.readings(id).unwrap().0.len();
        assert_eq!([count(ids[0]), count(ids[1])], [1, 0]);
        // The next screen shows something that was never asked for.
        *work.view.lock().unwrap() = vec![ids[2]];
        assert_eq!(plan(NOW + 1)[0].source, "c/d");
        // What is old by now is asked for at once when its screen comes back.
        *work.view.lock().unwrap() = vec![ids[0]];
        assert!(plan(NOW + 10).is_empty());
        assert_eq!(plan(NOW + 9000)[0].source, "a/b");
    }

    #[test]
    fn a_calendar_is_read_when_nobody_looks() {
        let work = Work::default();
        work.set_calendar("https://a.com/x");
        let all = [0, 10].map(|x| layout::placed(calendar::KIND, x, 0, 10, 6));
        for r in &all {
            work.set(r.id, String::new(), 0)
        }
        // The widgets and the one for rules read it together.
        let jobs = work.plan(&vec![all.to_vec()], true, 1_000_000);
        assert_eq!((jobs.len(), jobs[0].widgets.len()), (1, 3));
    }

    #[test]
    fn watchlist_rotates_cached_quotes() {
        let start = Instant::now();
        let mut e = Entry {
            checked: 1,
            asked: 7,
            readings: vec![Reading::default(), Reading::default()],
            ..Default::default()
        };
        e.rotate(start);
        e.rotate(start + Duration::from_secs(4));
        assert_eq!(e.index, 0);
        e.rotate(start + Duration::from_secs(5));
        assert_eq!(e.index, 1);
        assert_eq!(e.asked, 7);
        e.checked = 0;
        e.rotate(start + Duration::from_secs(20));
        assert_eq!(e.index, 1)
    }
}
