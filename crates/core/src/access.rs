use super::*;

pub const POLICY: &str = "access.json";
/// Bytes of recorded activity, and as many again in the file before it. With room for a second
/// Margo, as in the log.
const LIMIT: u64 = 960 * 1024;

#[derive(Clone, Default)]
pub struct Session {
    pub user: String,
    pub locked: bool,
    pub viewer: bool,
    pub tips: u8,
}

pub fn account() -> String {
    static USER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    USER.get_or_init(|| {
        if cfg!(any(test, feature = "testing")) {
            return "test".into();
        }
        #[cfg(windows)]
        let name = telemetry::run("whoami.exe", &[]);
        #[cfg(not(windows))]
        let name = telemetry::run("/usr/bin/id", &["-un"]);
        name.unwrap_or_default().trim().to_owned()
    })
    .clone()
}

impl Session {
    pub fn load() -> Self {
        let user = account();
        let owner = if profiles::stored() {
            match fs::read(profiles::file(0, POLICY)) {
                Ok(data) => {
                    serde_json::from_slice::<Option<String>>(&data).unwrap_or(Some(String::new()))
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => Some(String::new()),
            }
        } else {
            None
        };
        let tips = if profiles::stored() {
            fs::read(profiles::file(0, "tips.bin"))
                .unwrap_or_default()
                .first()
                .copied()
                .unwrap_or_default()
                | u8::from(profiles::file(0, "layout.bin").exists())
        } else {
            3
        };
        Self {
            viewer: owner.as_ref().is_some_and(|v| v.is_empty() || v != &user),
            locked: owner.is_some(),
            user,
            tips,
        }
    }
}

pub fn audit(s: &Deck, event: &str, target: impl std::fmt::Display) {
    if !profiles::stored() || std::env::args().any(|a| a == "--snap") {
        return;
    }
    let record = serde_json::json!({"time":chrono::Utc::now().to_rfc3339(),"account":s.access.user,"role":if s.access.viewer{"viewer"}else{"admin"},"action":event,"profile":s.profile,"target":target.to_string()});
    let file = profiles::file(0, "activity.jsonl");
    if let Err(e) = margo_log::append(&file, &record.to_string(), LIMIT) {
        margo_log::error("app", format!("Cannot record activity: {e}"))
    }
}
