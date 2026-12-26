use anyhow::{Result, anyhow};
use winit::event_loop::EventLoop;

const NO_SCREEN: &str = "There is no desktop here on which a window could open: neither WAYLAND_DISPLAY nor DISPLAY is \
                         set. Start it from the desktop, or from a terminal in it";
const WITHOUT: &str = "Without a window work skald dev --headless, skald check, skald test and skald build";
const LIBRARIES: &str = "A library for windows is missing. Needed are libwayland-client.so.0, \
                         libX11.so.6, libX11-xcb.so.1, libXcursor.so.1, \
                         libXi.so.6 and libxkbcommon-x11.so.0, on Debian and Ubuntu the packages \
                         libwayland-client0 libx11-6 libx11-xcb1 \
                         libxcursor1 libxi6 libxkbcommon-x11-0";
const NO_ANSWER: &str = "The desktop does not answer, so no window can open. DISPLAY or WAYLAND_DISPLAY names one \
                         that is not running, or that this user may not use";

pub fn begin<T: 'static>() -> Result<EventLoop<T>> {
    EventLoop::with_user_event().build().map_err(|e| {
        let why = e.to_string();
        meant(&why, crate::boot::finished().is_some()).map_or_else(|| e.into(), |t| anyhow!(t))
    })
}
fn meant(why: &str, finished: bool) -> Option<String> {
    let has = |words: &[&str]| words.iter().any(|w| why.contains(w));
    if has(&["neither WAYLAND_DISPLAY nor"]) {
        return Some(if finished { format!("{NO_SCREEN}.") } else { format!("{NO_SCREEN}. {WITHOUT}.") });
    }
    if has(&["shared libraries", "wayland library"]) {
        return Some(format!("{LIBRARIES}."));
    }
    has(&["open connection to X server", "find wayland compositor"]).then(|| format!("{NO_ANSWER}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_the_window_library_become_a_sentence_with_a_way_out() {
        let none = "os error at mod.rs:765: neither WAYLAND_DISPLAY nor WAYLAND_SOCKET nor DISPLAY is set.";
        assert!(meant(none, false).unwrap().contains("skald dev --headless"));
        assert!(!meant(none, true).unwrap().contains("skald"));
        let lacks = "os error at mod.rs:788: Failed to load one of xlib's shared libraries";
        assert!(meant(lacks, true).unwrap().contains("libxcursor1"));
        assert!(meant("os error at mod.rs:788: Failed to open connection to X server", true).is_some());
        assert!(meant("something else", true).is_none());
    }
}
