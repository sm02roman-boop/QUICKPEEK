//! Switches shared between the keyboard hook and the rest of the program.

use std::sync::atomic::{AtomicBool, Ordering};

use qp_core::keys::Action;

#[derive(Debug)]
pub struct Controls {
    /// Whether the shortcut is on.
    enabled: AtomicBool,
    /// Whether Esc, Left and Right belong to the preview.
    preview_visible: AtomicBool,
}

impl Controls {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled: AtomicBool::new(enabled),
            preview_visible: AtomicBool::new(false),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::SeqCst);
    }

    pub fn preview_visible(&self) -> bool {
        self.preview_visible.load(Ordering::SeqCst)
    }

    pub fn set_preview_visible(&self, visible: bool) {
        self.preview_visible.store(visible, Ordering::SeqCst);
    }

    /// Records the expected effect of an intercepted key at once, so that the
    /// next key is judged correctly before the preview has reacted. The owner
    /// of the preview corrects it if the effect does not happen.
    pub fn anticipate(&self, action: Action) {
        match action {
            Action::TogglePreview => {
                self.preview_visible.fetch_xor(true, Ordering::SeqCst);
            }
            Action::ClosePreview => self.set_preview_visible(false),
            Action::Previous | Action::Next => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_update_visibility_immediately() {
        let controls = Controls::new(true);
        controls.anticipate(Action::TogglePreview);
        assert!(controls.preview_visible());
        controls.anticipate(Action::Next);
        assert!(controls.preview_visible());
        controls.anticipate(Action::TogglePreview);
        assert!(!controls.preview_visible());
        controls.anticipate(Action::TogglePreview);
        controls.anticipate(Action::ClosePreview);
        assert!(!controls.preview_visible());
    }
}
