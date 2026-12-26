//! The Discord widget: who is in the call, who is talking, and buttons for the
//! microphone, the sound and favorite voice channels. The Discord app does the calling.
pub fn preview() -> bool {
    cfg!(any(test, feature = "testing"))
        || std::env::args().any(|a| a == "--scene" || a == "--snap")
}
