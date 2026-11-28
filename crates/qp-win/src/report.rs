//! What the keyboard hook saw and decided, in a form that can be printed.

use qp_core::keys::{Decision, Key, Modifiers};

use crate::focus_info::FocusInfo;

/// One key-down of a watched key while Explorer or the desktop was in front.
#[derive(Debug, Clone, Copy)]
pub struct KeyReport {
    pub key: Key,
    pub modifiers: Modifiers,
    pub focus: FocusInfo,
    pub decision: Decision,
    /// Whether the preview counted as visible before this key.
    pub preview_was_visible: bool,
    /// `true` when decisions are applied, `false` when keys are only observed.
    pub acting: bool,
}

impl KeyReport {
    /// What happened, or in observe mode what would have happened.
    pub fn verdict(&self) -> String {
        let prefix = if self.acting { "" } else { "would be " };
        match self.decision.action {
            Some(action) => format!("{prefix}intercepted: {action:?}"),
            None if self.decision.swallow => format!("{prefix}swallowed (key held down)"),
            None => format!("{prefix}passed through: {}", self.pass_reason()),
        }
    }

    fn pass_reason(&self) -> &'static str {
        if !self.focus.is_file_view() {
            "focus is not the file list"
        } else if self.modifiers.any() {
            "a modifier key is held"
        } else if self.key == Key::Space {
            "typing detected, or the key is still held"
        } else if !self.preview_was_visible {
            "the preview is not visible"
        } else {
            "the key is still held"
        }
    }

    pub fn describe(&self) -> String {
        let yes_no = |value| if value { "yes" } else { "no" };
        format!(
            "{key:?} -> {verdict}\n  \
             foreground: {foreground} (0x{foreground_window:X})\n  \
             focus: {chain} (0x{focus_window:X})\n  \
             caret: {caret}, menu or move/size: {modal}, file list: {list}",
            key = self.key,
            verdict = self.verdict(),
            foreground = self.focus.foreground_class.as_str(),
            foreground_window = self.focus.foreground,
            chain = self.focus.chain(),
            focus_window = self.focus.focus,
            caret = yes_no(self.focus.caret_active),
            modal = yes_no(self.focus.modal_loop_active),
            list = yes_no(self.focus.is_file_view()),
        )
    }
}

#[cfg(test)]
mod tests {
    use qp_core::keys::Action;

    use super::*;
    use crate::focus_info::tests::explorer;

    fn report(key: Key, chain: &[&str], decision: Decision) -> KeyReport {
        KeyReport {
            key,
            modifiers: Modifiers::default(),
            focus: explorer(chain),
            decision,
            preview_was_visible: false,
            acting: false,
        }
    }

    const LIST: [&str; 2] = ["DirectUIHWND", "SHELLDLL_DefView"];

    #[test]
    fn observe_mode_says_what_would_happen() {
        let decision = Decision {
            swallow: true,
            action: Some(Action::TogglePreview),
        };
        let mut report = report(Key::Space, &LIST, decision);
        assert_eq!(report.verdict(), "would be intercepted: TogglePreview");
        report.acting = true;
        assert_eq!(report.verdict(), "intercepted: TogglePreview");
    }

    #[test]
    fn pass_reasons_name_the_rule_that_applied() {
        let rename = report(Key::Space, &["Edit", "SHELLDLL_DefView"], Decision::PASS);
        assert!(rename.verdict().ends_with("focus is not the file list"));

        let typing = report(Key::Space, &LIST, Decision::PASS);
        assert!(typing.verdict().contains("typing detected"));

        let hidden = report(Key::Escape, &LIST, Decision::PASS);
        assert!(hidden.verdict().ends_with("the preview is not visible"));
    }

    #[test]
    fn description_includes_the_focus_chain() {
        let text = report(Key::Space, &LIST, Decision::PASS).describe();
        assert!(text.contains("DirectUIHWND < SHELLDLL_DefView"), "{text}");
        assert!(text.contains("file list: yes"), "{text}");
    }
}
