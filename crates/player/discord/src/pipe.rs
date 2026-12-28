//! What every local connection to Discord has in common.

/// What a packet holds.
pub const HELLO: u32 = 0;
pub const FRAME: u32 = 1;
pub const CLOSE: u32 = 2;
pub const PING: u32 = 3;
pub const PONG: u32 = 4;

/// Where Discord may listen. Each copy of it that runs takes the next number.
pub fn places() -> impl Iterator<Item = String> {
    #[cfg(windows)]
    let folders = [r"\\.\pipe\".to_owned()];
    #[cfg(unix)]
    let folders = {
        let start = ["XDG_RUNTIME_DIR", "TMPDIR"]
            .into_iter()
            .find_map(|name| std::env::var(name).ok())
            .unwrap_or_else(|| "/tmp".into());
        // The last two are Flatpak and Snap, which give it a folder of its own.
        ["", "app/com.discordapp.Discord/", "snap.discord/"].map(|inner| format!("{start}/{inner}"))
    };
    folders
        .into_iter()
        .flat_map(|folder| (0..10).map(move |n| format!("{folder}discord-ipc-{n}")))
}

pub fn packet(code: u32, body: &[u8]) -> Vec<u8> {
    let mut packet = code.to_le_bytes().to_vec();
    packet.extend((body.len() as u32).to_le_bytes());
    packet.extend(body);
    packet
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_looks_in_ten_places_of_each_folder() {
        let all: Vec<_> = places().collect();
        assert_eq!(all.len(), if cfg!(windows) { 10 } else { 30 });
        assert!(all[9].ends_with("discord-ipc-9"));
        #[cfg(unix)]
        for (at, end) in [
            (10, "/app/com.discordapp.Discord/discord-ipc-0"),
            (29, "/snap.discord/discord-ipc-9"),
        ] {
            assert!(all[at].ends_with(end))
        }
        #[cfg(windows)]
        assert_eq!(all[0], r"\\.\pipe\discord-ipc-0");
    }
}
