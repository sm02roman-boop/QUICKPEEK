//! Decides what the keyboard hook does with each key event.
//!
//! The rule is to fail open: unless it is certain that a key was meant for a
//! file in Explorer, the key passes through untouched.
//!
//! This code runs inside a low-level keyboard hook, which Windows removes if it
//! is slow. It must not block or allocate.

/// A character key within this time before Space means the user is typing
/// (Explorer's type-to-select, for example "my report").
pub const TYPING_WINDOW_MS: u32 = 1000;

/// A held key repeats far more often than this (the longest Windows repeat
/// delay is about one second). A longer gap means its key-up was never seen,
/// for example because the secure desktop took over.
const LOST_KEY_UP_MS: u32 = 1500;

const FILE_VIEW_CLASSES: [&str; 2] = ["DirectUIHWND", "SysListView32"];
const FILE_WINDOW_CLASSES: [&str; 4] = ["CabinetWClass", "ExploreWClass", "Progman", "WorkerW"];

/// What the hook could learn about the focused window without blocking.
#[derive(Debug, Clone, Copy)]
pub struct FocusSnapshot<'a> {
    /// Class of the foreground top-level window.
    pub foreground_class: &'a str,
    /// Class of the control that has keyboard focus.
    pub focus_class: &'a str,
    /// Whether the focused control has a `SHELLDLL_DefView` ancestor.
    pub focus_in_shell_view: bool,
    /// Whether a text caret is active.
    pub caret_active: bool,
    /// Whether a menu or a move/size loop is active.
    pub modal_loop_active: bool,
}

impl FocusSnapshot<'_> {
    /// True only when focus is on the file list of Explorer or the desktop.
    ///
    /// This is an allow-list, so the rename box, address bar, search box and
    /// navigation tree are excluded without being recognised one by one.
    pub fn is_file_view(&self) -> bool {
        FILE_WINDOW_CLASSES.contains(&self.foreground_class)
            && FILE_VIEW_CLASSES.contains(&self.focus_class)
            && self.focus_in_shell_view
            && !self.caret_active
            && !self.modal_loop_active
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Space,
    Escape,
    Left,
    Right,
    /// A key that produces a character, used to detect typing.
    Character,
    /// Anything else.
    Other,
}

impl Key {
    /// Maps a Windows virtual-key code.
    pub fn from_virtual_key(code: u32) -> Self {
        match code {
            0x20 => Self::Space,
            0x1B => Self::Escape,
            0x25 => Self::Left,
            0x27 => Self::Right,
            // Digits, letters, numeric keypad, punctuation, input method
            // editors and synthesised Unicode characters.
            0x30..=0x39
            | 0x41..=0x5A
            | 0x60..=0x6F
            | 0xBA..=0xC0
            | 0xDB..=0xDF
            | 0xE2
            | 0xE5
            | 0xE7 => Self::Character,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

impl Modifiers {
    pub fn any(self) -> bool {
        self.ctrl || self.alt || self.shift || self.win
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub key: Key,
    /// `true` for key-down, `false` for key-up.
    pub down: bool,
    pub modifiers: Modifiers,
    /// Millisecond tick count from the hook. It wraps about every 49 days.
    pub time_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    TogglePreview,
    ClosePreview,
    Previous,
    Next,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    /// Stop the key from reaching other applications.
    pub swallow: bool,
    pub action: Option<Action>,
}

impl Decision {
    pub const PASS: Self = Self {
        swallow: false,
        action: None,
    };
    const SWALLOW: Self = Self {
        swallow: true,
        action: None,
    };

    fn perform(action: Action) -> Self {
        Self {
            swallow: true,
            action: Some(action),
        }
    }
}

/// A key that is currently held down and what was decided when it went down.
#[derive(Debug, Clone, Copy)]
struct Held {
    swallowed: bool,
    last_down_ms: u32,
}

#[derive(Debug)]
pub struct Interceptor {
    enabled: bool,
    preview_visible: bool,
    last_typed_ms: Option<u32>,
    /// Indexed by [`slot`].
    held: [Option<Held>; 4],
}

impl Interceptor {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            preview_visible: false,
            last_typed_ms: None,
            held: [None; 4],
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn set_preview_visible(&mut self, visible: bool) {
        self.preview_visible = visible;
    }

    /// Forgets held keys and typing, for use after unlock or resume.
    pub fn reset(&mut self) {
        self.held = [None; 4];
        self.last_typed_ms = None;
    }

    /// Decides the fate of one key event.
    ///
    /// `in_file_view` is only called when the answer matters, so the caller can
    /// collect the focus information lazily.
    pub fn on_key(&mut self, event: KeyEvent, in_file_view: impl FnOnce() -> bool) -> Decision {
        let Some(slot) = slot(event.key) else {
            let Modifiers { ctrl, alt, win, .. } = event.modifiers;
            // Ctrl+Alt together is AltGr, which types characters.
            let shortcut = win || ctrl != alt;
            if event.down && event.key == Key::Character && !shortcut {
                self.last_typed_ms = Some(event.time_ms);
            }
            return Decision::PASS;
        };

        if !event.down {
            // A key-up follows its key-down, wherever focus has moved since.
            return match self.held[slot].take() {
                Some(held) if held.swallowed => Decision::SWALLOW,
                _ => Decision::PASS,
            };
        }

        let repeat_of = self.held[slot]
            .filter(|held| event.time_ms.wrapping_sub(held.last_down_ms) <= LOST_KEY_UP_MS);

        let decision = match repeat_of {
            Some(held) => self.on_repeat(event, held, in_file_view),
            None => self.on_press(event, in_file_view),
        };

        // A Space passed on because the user is typing extends the typing. Any
        // other passed Space (say, in our own preview window) must not delay
        // the next preview.
        if event.key == Key::Space && !decision.swallow && self.is_typing(event.time_ms) {
            self.last_typed_ms = Some(event.time_ms);
        }

        self.held[slot] = Some(Held {
            // A repeat never changes how the eventual key-up is treated.
            swallowed: repeat_of.map_or(decision.swallow, |held| held.swallowed),
            last_down_ms: event.time_ms,
        });
        decision
    }

    fn on_press(&self, event: KeyEvent, in_file_view: impl FnOnce() -> bool) -> Decision {
        if !self.enabled || event.modifiers.any() {
            return Decision::PASS;
        }
        let action = match event.key {
            Key::Space if !self.is_typing(event.time_ms) => Action::TogglePreview,
            Key::Escape if self.preview_visible => Action::ClosePreview,
            Key::Left if self.preview_visible => Action::Previous,
            Key::Right if self.preview_visible => Action::Next,
            _ => return Decision::PASS,
        };
        if in_file_view() {
            Decision::perform(action)
        } else {
            Decision::PASS
        }
    }

    /// Auto-repeat: holding an arrow keeps moving; holding Space or Esc does
    /// not toggle again. A press that was passed through keeps passing.
    fn on_repeat(
        &self,
        event: KeyEvent,
        held: Held,
        in_file_view: impl FnOnce() -> bool,
    ) -> Decision {
        if !held.swallowed {
            return Decision::PASS;
        }
        match event.key {
            Key::Left | Key::Right => match self.on_press(event, in_file_view) {
                // Focus or state changed mid-repeat: stop acting, and keep the
                // repeats away from whatever has focus now.
                Decision { action: None, .. } => Decision::SWALLOW,
                navigate => navigate,
            },
            _ => Decision::SWALLOW,
        }
    }

    fn is_typing(&self, now_ms: u32) -> bool {
        self.last_typed_ms
            .is_some_and(|typed| now_ms.wrapping_sub(typed) < TYPING_WINDOW_MS)
    }
}

fn slot(key: Key) -> Option<usize> {
    match key {
        Key::Space => Some(0),
        Key::Escape => Some(1),
        Key::Left => Some(2),
        Key::Right => Some(3),
        Key::Character | Key::Other => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(key: Key, down: bool, time_ms: u32) -> KeyEvent {
        KeyEvent {
            key,
            down,
            modifiers: Modifiers::default(),
            time_ms,
        }
    }

    fn down(it: &mut Interceptor, key: Key, time_ms: u32) -> Decision {
        it.on_key(event(key, true, time_ms), || true)
    }

    fn up(it: &mut Interceptor, key: Key, time_ms: u32) -> Decision {
        // Key-up handling must not depend on focus.
        it.on_key(event(key, false, time_ms), || false)
    }

    fn explorer(focus_class: &str) -> FocusSnapshot<'_> {
        FocusSnapshot {
            foreground_class: "CabinetWClass",
            focus_class,
            focus_in_shell_view: true,
            caret_active: false,
            modal_loop_active: false,
        }
    }

    #[test]
    fn virtual_key_codes_map_to_keys() {
        let cases = [
            (0x20, Key::Space),
            (0x1B, Key::Escape),
            (0x25, Key::Left),
            (0x27, Key::Right),
            (u32::from(b'A'), Key::Character),
            (u32::from(b'7'), Key::Character),
            (0x61, Key::Character),
            (0xBE, Key::Character),
            (0xE7, Key::Character),
            // Up, Down, Enter, Tab, Shift, F5.
            (0x26, Key::Other),
            (0x28, Key::Other),
            (0x0D, Key::Other),
            (0x09, Key::Other),
            (0x10, Key::Other),
            (0x74, Key::Other),
        ];
        for (code, key) in cases {
            assert_eq!(Key::from_virtual_key(code), key, "{code:#x}");
        }
    }

    #[test]
    fn file_list_and_desktop_are_file_views() {
        assert!(explorer("DirectUIHWND").is_file_view());
        let desktop = FocusSnapshot {
            foreground_class: "WorkerW",
            ..explorer("SysListView32")
        };
        assert!(desktop.is_file_view());
    }

    #[test]
    fn anything_that_is_not_certainly_the_file_list_is_rejected() {
        let rejected = [
            explorer("Edit"),
            explorer("SysTreeView32"),
            explorer("Windows.UI.Core.CoreWindow"),
            explorer("Microsoft.UI.Content.DesktopChildSiteBridge"),
            explorer(""),
            FocusSnapshot {
                focus_in_shell_view: false,
                ..explorer("DirectUIHWND")
            },
            FocusSnapshot {
                caret_active: true,
                ..explorer("DirectUIHWND")
            },
            FocusSnapshot {
                modal_loop_active: true,
                ..explorer("DirectUIHWND")
            },
            // Open/Save dialogs and other applications.
            FocusSnapshot {
                foreground_class: "#32770",
                ..explorer("DirectUIHWND")
            },
            FocusSnapshot {
                foreground_class: "Chrome_WidgetWin_1",
                ..explorer("DirectUIHWND")
            },
        ];
        for snapshot in rejected {
            assert!(!snapshot.is_file_view(), "{snapshot:?}");
        }
    }

    #[test]
    fn space_in_the_file_view_toggles_and_swallows_both_edges() {
        let mut it = Interceptor::new(true);
        assert_eq!(
            down(&mut it, Key::Space, 5000),
            Decision::perform(Action::TogglePreview)
        );
        assert_eq!(up(&mut it, Key::Space, 5050), Decision::SWALLOW);
    }

    #[test]
    fn space_outside_the_file_view_is_untouched() {
        let mut it = Interceptor::new(true);
        assert_eq!(
            it.on_key(event(Key::Space, true, 5000), || false),
            Decision::PASS
        );
        assert_eq!(up(&mut it, Key::Space, 5050), Decision::PASS);
    }

    #[test]
    fn disabled_shortcut_passes_everything() {
        let mut it = Interceptor::new(false);
        it.set_preview_visible(true);
        for key in [Key::Space, Key::Escape, Key::Left, Key::Right] {
            assert_eq!(down(&mut it, key, 5000), Decision::PASS, "{key:?}");
        }
    }

    #[test]
    fn modified_keys_are_windows_shortcuts_and_pass() {
        let modifiers = [
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
            Modifiers {
                alt: true,
                ..Modifiers::default()
            },
            Modifiers {
                shift: true,
                ..Modifiers::default()
            },
            Modifiers {
                win: true,
                ..Modifiers::default()
            },
        ];
        for modifiers in modifiers {
            let mut it = Interceptor::new(true);
            let event = KeyEvent {
                modifiers,
                ..event(Key::Space, true, 5000)
            };
            assert_eq!(it.on_key(event, || true), Decision::PASS, "{modifiers:?}");
        }
    }

    #[test]
    fn space_while_typing_a_file_name_passes_until_the_window_expires() {
        let mut it = Interceptor::new(true);
        down(&mut it, Key::Character, 5000);
        assert_eq!(down(&mut it, Key::Space, 5999), Decision::PASS);
        up(&mut it, Key::Space, 6010);
        // The passed Space counts as typing too.
        assert_eq!(down(&mut it, Key::Space, 6500), Decision::PASS);
        up(&mut it, Key::Space, 6510);
        assert_eq!(
            down(&mut it, Key::Space, 7500).action,
            Some(Action::TogglePreview)
        );
    }

    #[test]
    fn space_used_elsewhere_does_not_delay_the_next_preview() {
        let mut it = Interceptor::new(true);
        // Space closes the preview from its own window: passed through.
        assert_eq!(
            it.on_key(event(Key::Space, true, 5000), || false),
            Decision::PASS
        );
        up(&mut it, Key::Space, 5050);
        assert_eq!(
            down(&mut it, Key::Space, 5200).action,
            Some(Action::TogglePreview)
        );
    }

    #[test]
    fn shifted_letters_are_typing_but_ctrl_shortcuts_are_not() {
        let mut it = Interceptor::new(true);
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        it.on_key(
            KeyEvent {
                modifiers: shift,
                ..event(Key::Character, true, 5000)
            },
            || true,
        );
        assert_eq!(down(&mut it, Key::Space, 5100), Decision::PASS);

        let mut it = Interceptor::new(true);
        let ctrl = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        it.on_key(
            KeyEvent {
                modifiers: ctrl,
                ..event(Key::Character, true, 5000)
            },
            || true,
        );
        assert_eq!(
            down(&mut it, Key::Space, 5100).action,
            Some(Action::TogglePreview)
        );
    }

    #[test]
    fn altgr_characters_count_as_typing() {
        // Windows reports AltGr as Ctrl+Alt.
        let mut it = Interceptor::new(true);
        let alt_gr = Modifiers {
            ctrl: true,
            alt: true,
            ..Modifiers::default()
        };
        let typed = KeyEvent {
            modifiers: alt_gr,
            ..event(Key::Character, true, 5000)
        };
        it.on_key(typed, || true);
        assert_eq!(down(&mut it, Key::Space, 5100), Decision::PASS);
    }

    #[test]
    fn escape_and_arrows_only_act_while_the_preview_is_visible() {
        let cases = [
            (Key::Escape, Action::ClosePreview),
            (Key::Left, Action::Previous),
            (Key::Right, Action::Next),
        ];
        for (key, action) in cases {
            let mut it = Interceptor::new(true);
            assert_eq!(down(&mut it, key, 5000), Decision::PASS, "{key:?} hidden");
            up(&mut it, key, 5010);
            it.set_preview_visible(true);
            assert_eq!(
                down(&mut it, key, 6000),
                Decision::perform(action),
                "{key:?} visible"
            );
        }
    }

    #[test]
    fn holding_space_toggles_once() {
        let mut it = Interceptor::new(true);
        assert!(down(&mut it, Key::Space, 5000).action.is_some());
        for time in [5500, 5533, 5566] {
            assert_eq!(down(&mut it, Key::Space, time), Decision::SWALLOW);
        }
        assert_eq!(up(&mut it, Key::Space, 5600), Decision::SWALLOW);
    }

    #[test]
    fn holding_an_arrow_keeps_navigating() {
        let mut it = Interceptor::new(true);
        it.set_preview_visible(true);
        for time in [5000, 5500, 5533] {
            assert_eq!(down(&mut it, Key::Right, time).action, Some(Action::Next));
        }
    }

    #[test]
    fn arrow_repeats_stop_acting_when_focus_leaves_without_leaking() {
        let mut it = Interceptor::new(true);
        it.set_preview_visible(true);
        down(&mut it, Key::Right, 5000);
        assert_eq!(
            it.on_key(event(Key::Right, true, 5500), || false),
            Decision::SWALLOW
        );
        assert_eq!(up(&mut it, Key::Right, 5600), Decision::SWALLOW);
    }

    #[test]
    fn a_passed_press_stays_passed_while_repeating() {
        let mut it = Interceptor::new(true);
        it.on_key(event(Key::Space, true, 5000), || false);
        // Focus moves to the file list while Space is still held.
        assert_eq!(down(&mut it, Key::Space, 5500), Decision::PASS);
        assert_eq!(up(&mut it, Key::Space, 5600), Decision::PASS);
    }

    #[test]
    fn a_lost_key_up_does_not_disable_the_shortcut() {
        let mut it = Interceptor::new(true);
        down(&mut it, Key::Space, 5000);
        // No key-up arrives; much later the user presses Space again.
        assert_eq!(
            down(&mut it, Key::Space, 20_000).action,
            Some(Action::TogglePreview)
        );
    }

    #[test]
    fn key_up_is_still_swallowed_if_disabled_in_between() {
        let mut it = Interceptor::new(true);
        down(&mut it, Key::Space, 5000);
        it.set_enabled(false);
        assert_eq!(up(&mut it, Key::Space, 5100), Decision::SWALLOW);
    }

    #[test]
    fn typing_detection_survives_tick_counter_wraparound() {
        let mut it = Interceptor::new(true);
        down(&mut it, Key::Character, u32::MAX - 100);
        assert_eq!(down(&mut it, Key::Space, 200), Decision::PASS);
        up(&mut it, Key::Space, 210);
        assert!(down(&mut it, Key::Space, 5000).action.is_some());
    }

    #[test]
    fn focus_is_not_queried_when_it_cannot_matter() {
        let mut it = Interceptor::new(true);
        let never = || -> bool { panic!("focus queried") };
        it.on_key(event(Key::Character, true, 100), never);
        it.on_key(event(Key::Other, true, 110), never);
        it.on_key(event(Key::Escape, true, 120), never);
        it.on_key(event(Key::Space, false, 130), never);
    }
}
