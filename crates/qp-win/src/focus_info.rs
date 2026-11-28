//! A copy of the focus state at the moment of a key press.
//!
//! It is filled inside the keyboard hook, so it is a fixed-size value that
//! needs no heap allocation.

use std::fmt;

use qp_core::keys::FocusSnapshot;

/// How many parents of the focused control are recorded.
pub const MAX_ANCESTORS: usize = 12;

/// Longer than any class name the rules compare against.
const CLASS_CAPACITY: usize = 96;

/// A window class name. Non-ASCII characters are replaced by `?`.
#[derive(Clone, Copy)]
pub struct ClassName {
    bytes: [u8; CLASS_CAPACITY],
    len: usize,
}

impl ClassName {
    pub fn from_utf16(units: &[u16]) -> Self {
        let mut name = Self::default();
        for (slot, &unit) in name.bytes.iter_mut().zip(units) {
            *slot = u8::try_from(unit)
                .ok()
                .filter(|byte| byte.is_ascii_graphic() || *byte == b' ')
                .unwrap_or(b'?');
            name.len += 1;
        }
        name
    }

    pub fn as_str(&self) -> &str {
        // Only ASCII is ever stored, so this cannot fail.
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}

impl Default for ClassName {
    fn default() -> Self {
        Self {
            bytes: [0; CLASS_CAPACITY],
            len: 0,
        }
    }
}

impl fmt::Debug for ClassName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

/// The kind of window in the foreground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Explorer,
    Desktop,
    Other,
}

impl Surface {
    pub fn of(foreground_class: &str) -> Self {
        match foreground_class {
            "CabinetWClass" | "ExploreWClass" => Self::Explorer,
            "Progman" | "WorkerW" => Self::Desktop,
            _ => Self::Other,
        }
    }
}

/// Window handles are kept as integers so this type works on every platform.
#[derive(Debug, Clone, Copy, Default)]
pub struct FocusInfo {
    pub foreground: isize,
    pub foreground_class: ClassName,
    pub focus: isize,
    pub focus_class: ClassName,
    /// Parents of the focused control, nearest first.
    pub ancestors: [ClassName; MAX_ANCESTORS],
    pub ancestor_count: usize,
    pub caret_active: bool,
    pub modal_loop_active: bool,
}

impl FocusInfo {
    pub fn surface(&self) -> Surface {
        Surface::of(self.foreground_class.as_str())
    }

    pub fn ancestors(&self) -> &[ClassName] {
        &self.ancestors[..self.ancestor_count.min(MAX_ANCESTORS)]
    }

    pub fn snapshot(&self) -> FocusSnapshot<'_> {
        FocusSnapshot {
            foreground_class: self.foreground_class.as_str(),
            focus_class: self.focus_class.as_str(),
            focus_in_shell_view: self
                .ancestors()
                .iter()
                .any(|class| class.as_str() == "SHELLDLL_DefView"),
            caret_active: self.caret_active,
            modal_loop_active: self.modal_loop_active,
        }
    }

    pub fn is_file_view(&self) -> bool {
        self.snapshot().is_file_view()
    }

    /// The focused control and its parents, for example `Edit < DirectUIHWND`.
    pub fn chain(&self) -> String {
        std::iter::once(&self.focus_class)
            .chain(self.ancestors())
            .map(ClassName::as_str)
            .collect::<Vec<_>>()
            .join(" < ")
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn class(name: &str) -> ClassName {
        ClassName::from_utf16(&name.encode_utf16().collect::<Vec<_>>())
    }

    /// A focus state with `chain[0]` focused inside an Explorer window.
    pub(crate) fn explorer(chain: &[&str]) -> FocusInfo {
        let mut info = FocusInfo {
            foreground_class: class("CabinetWClass"),
            focus_class: class(chain[0]),
            ancestor_count: chain.len() - 1,
            ..FocusInfo::default()
        };
        for (slot, name) in info.ancestors.iter_mut().zip(&chain[1..]) {
            *slot = class(name);
        }
        info
    }

    #[test]
    fn class_names_are_converted_and_truncated() {
        assert_eq!(class("CabinetWClass").as_str(), "CabinetWClass");
        assert_eq!(class("ক\n").as_str(), "??");
        assert_eq!(class(&"x".repeat(300)).as_str().len(), CLASS_CAPACITY);
        assert_eq!(class("").as_str(), "");
    }

    #[test]
    fn file_list_requires_a_shell_view_parent() {
        let list = explorer(&["DirectUIHWND", "SHELLDLL_DefView", "ShellTabWindowClass"]);
        assert!(list.is_file_view());
        // The same control class outside a shell view is not the file list.
        assert!(!explorer(&["DirectUIHWND", "DUIViewWndClassName"]).is_file_view());
    }

    #[test]
    fn rename_box_inside_the_file_list_is_not_the_file_list() {
        let rename = explorer(&["Edit", "DirectUIHWND", "SHELLDLL_DefView"]);
        assert!(!rename.is_file_view());
        assert_eq!(rename.chain(), "Edit < DirectUIHWND < SHELLDLL_DefView");
    }

    #[test]
    fn an_impossible_ancestor_count_does_not_panic() {
        let info = FocusInfo {
            ancestor_count: usize::MAX,
            ..FocusInfo::default()
        };
        assert_eq!(info.ancestors().len(), MAX_ANCESTORS);
    }

    #[test]
    fn surfaces_are_recognised() {
        assert_eq!(Surface::of("CabinetWClass"), Surface::Explorer);
        assert_eq!(Surface::of("WorkerW"), Surface::Desktop);
        assert_eq!(Surface::of("Notepad"), Surface::Other);
    }
}
