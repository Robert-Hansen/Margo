//! Which agents tell Margo what they do. Each has a switch of its own, because it changes the
//! settings of another program.
use super::*;
use controls::{body, setting};
use rune_kit::Kit;

pub fn settings(s: &Deck, k: &Kit) -> Vec<El> {
    let (told, measured, fault) = {
        let mut a = s.agents.lock().unwrap();
        if !a.loaded {
            a.load()
        }
        (a.told, a.measured, a.fault)
    };
    let switch = |name: &str, help: &str, key: &str, on: bool, f: fn(&mut Agents, bool)| {
        let toggle = controls::toggle(name, on)
            .on_toggle(move |s: &mut Deck| f(&mut s.agents.lock().unwrap(), !on))
            .build(k)
            .key(key.to_owned());
        setting(name, help, toggle)
    };
    let mut rows = vec![
        switch(
            Tool::Claude.name(),
            t!("agents-claude-help"),
            "agents-claude",
            told[0],
            |a, on| a.tell(Tool::Claude, on),
        ),
        switch(
            t!("agents-limits-name"),
            t!("agents-limits-help"),
            "agents-limits",
            measured,
            Agents::measure,
        ),
        switch(
            Tool::Codex.name(),
            t!("agents-codex-help"),
            "agents-codex",
            told[1],
            |a, on| a.tell(Tool::Codex, on),
        ),
    ];
    if let Some(fault) = fault {
        let text = match fault {
            Fault::Missing => t!("agents-missing"),
            Fault::Broken => t!("agents-broken"),
            Fault::Save => t!("agents-save"),
            Fault::Taken => t!("agents-taken"),
        };
        rows.push(body(text).wrap().color(red()).py(10.).key("agents-fault"))
    }
    rows
}
