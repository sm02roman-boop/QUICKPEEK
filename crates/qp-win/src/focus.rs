//! Reads the focus state with calls that never wait on another process, so it is
//! safe to use inside the keyboard hook.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GA_PARENT, GUI_CARETBLINKING, GUI_INMENUMODE, GUI_INMOVESIZE, GUI_POPUPMENUMODE,
    GUI_SYSTEMMENUMODE, GUITHREADINFO, GetAncestor, GetClassNameW, GetForegroundWindow,
    GetGUIThreadInfo,
};

use crate::focus_info::{ClassName, FocusInfo, MAX_ANCESTORS};

pub fn class_name(window: HWND) -> ClassName {
    let mut buffer = [0u16; 256];
    // SAFETY: the buffer is a writable slice whose length the binding passes on.
    // Any handle value is accepted; a bad one makes the call return zero.
    let length = unsafe { GetClassNameW(window, &mut buffer) };
    let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
    ClassName::from_utf16(&buffer[..length])
}

/// The class of the foreground window.
pub fn foreground() -> (HWND, ClassName) {
    // SAFETY: takes no arguments; may return a null handle.
    let window = unsafe { GetForegroundWindow() };
    (window, class_name(window))
}

/// Captures the focus state of the foreground thread.
///
/// If Windows cannot report it, the focus stays empty, which no rule treats as
/// the file list.
pub fn capture() -> FocusInfo {
    let (window, foreground_class) = foreground();
    let mut info = FocusInfo {
        foreground: window.0 as isize,
        foreground_class,
        ..FocusInfo::default()
    };

    let mut thread = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..GUITHREADINFO::default()
    };
    // SAFETY: `thread` is writable and its size field is set. Thread id zero
    // means the foreground thread.
    if unsafe { GetGUIThreadInfo(0, &mut thread) }.is_err() {
        return info;
    }

    let modal = [
        GUI_INMENUMODE,
        GUI_SYSTEMMENUMODE,
        GUI_POPUPMENUMODE,
        GUI_INMOVESIZE,
    ];
    info.modal_loop_active = modal.iter().any(|&flag| thread.flags.contains(flag));
    info.caret_active = !thread.hwndCaret.0.is_null() || thread.flags.contains(GUI_CARETBLINKING);
    info.focus = thread.hwndFocus.0 as isize;
    if thread.hwndFocus.0.is_null() {
        return info;
    }
    info.focus_class = class_name(thread.hwndFocus);

    let mut current = thread.hwndFocus;
    while info.ancestor_count < MAX_ANCESTORS {
        // SAFETY: any handle value is accepted; the result is null at the top
        // of the tree or if the window has gone.
        let parent = unsafe { GetAncestor(current, GA_PARENT) };
        if parent.0.is_null() {
            break;
        }
        info.ancestors[info.ancestor_count] = class_name(parent);
        info.ancestor_count += 1;
        current = parent;
    }
    info
}
