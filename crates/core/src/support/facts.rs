use super::Deck;
use margo_log::report::Facts;

pub fn facts(s: &Deck) -> Facts {
    let displays = s
        .displays
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let main = if d.primary { ", primary" } else { "" };
            let selected = if i == s.selected { ", Margo" } else { "" };
            format!(
                "{} × {} at {:.0}%{main}{selected}",
                d.size.0,
                d.size.1,
                d.scale * 100.
            )
        })
        .collect();
    let version = margo_version::current();
    let channel = if version.is_nightly() {
        "Nightly"
    } else {
        "Stable"
    };
    let kind = if !margo_version::released() {
        "source"
    } else if std::env::current_exe().is_ok_and(|p| p.with_file_name("uninstall.exe").is_file()) {
        "installer"
    } else {
        "folder"
    };
    Facts {
        margo: format!("{version}, {channel}, {kind}"),
        build: margo_version::commit().map_or_else(
            || version.to_string(),
            |commit| format!("{version} ({commit})"),
        ),
        system: sysinfo::System::long_os_version().unwrap_or_else(|| std::env::consts::OS.into()),
        processor: s.sys.cpus().first().map_or_else(String::new, |cpu| {
            format!("{}, {} threads", cpu.brand().trim(), s.sys.cpus().len())
        }),
        graphics: s.support.graphics.get().cloned().unwrap_or_default(),
        memory: format!(
            "{:.1} GiB total",
            s.sys.total_memory() as f64 / (1024. * 1024. * 1024.)
        ),
        displays,
        screens: s.layouts.len(),
        widgets: s.layouts.iter().map(Vec::len).sum(),
    }
}
