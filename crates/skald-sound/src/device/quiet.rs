#[cfg(target_os = "linux")]
pub(super) fn quietly<T>(f: impl FnOnce() -> T) -> T {
    let heard = alsa::Output::local_error_handler();
    let done = f();
    if let Ok(heard) = heard {
        let text = heard.borrow().to_string();
        if !text.trim().is_empty() {
            log::debug!("ALSA: {}", text.trim());
        }
    }
    done
}
#[cfg(not(target_os = "linux"))]
pub(super) fn quietly<T>(f: impl FnOnce() -> T) -> T {
    f()
}
