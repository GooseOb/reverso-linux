use arboard::{Clipboard, GetExtLinux, LinuxClipboardKind, SetExtLinux};

/// A cached clipboard handle; created lazily on the first access.
pub type Slot = Option<Clipboard>;

pub fn get_text(slot: &mut Slot, kind: LinuxClipboardKind) -> Option<String> {
    if slot.is_none() {
        *slot = Clipboard::new().ok();
    }
    let cb = slot.as_mut()?;
    cb.get().clipboard(kind).text().ok()
}

pub fn set_text(slot: &mut Slot, text: &str, kind: LinuxClipboardKind) {
    if slot.is_none() {
        *slot = Clipboard::new().ok();
    }
    if let Some(cb) = slot.as_mut() {
        let _ = cb.set().clipboard(kind).text(text.to_string());
    }
}

/// Text currently selected with the mouse in another app (X11/Wayland PRIMARY).
pub fn read_primary() -> Option<String> {
    get_text(&mut None, LinuxClipboardKind::Primary)
}
