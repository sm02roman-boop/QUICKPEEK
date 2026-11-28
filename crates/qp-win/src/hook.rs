//! The low-level keyboard hook.
//!
//! Windows calls the hook on the installing thread and removes a hook that is
//! slow. The callback therefore only reads window state, applies the rules and
//! hands a report to another thread without ever waiting.
//!
//! Only Space, Esc, Left and Right are reported, and only while Explorer or the
//! desktop is in front. Which character keys are pressed is never stored or
//! reported; only the time of the last one is kept, to detect typing.

use std::cell::RefCell;
use std::sync::mpsc::{SyncSender, TrySendError};

use qp_core::keys::{Action, Interceptor, Key, KeyEvent, Modifiers};
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, MSG,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};
use windows::core::PCWSTR;

use crate::focus;
use crate::focus_info::Surface;
use crate::report::KeyReport;
use crate::watch::{self, WindowEvent};

/// What the hook thread sends to the thread that does the slow work.
#[derive(Debug, Clone, Copy)]
// Boxing the larger variant would allocate memory on the hook thread.
#[allow(clippy::large_enum_variant)]
pub enum Message {
    Key(KeyReport),
    Window(WindowEvent),
}

#[derive(Debug)]
struct State {
    interceptor: Interceptor,
    preview_visible: bool,
    acting: bool,
    sender: SyncSender<Message>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

/// Removes the hook when dropped.
struct Hook(HHOOK);

impl Drop for Hook {
    fn drop(&mut self) {
        // SAFETY: the handle came from `SetWindowsHookExW` and is released once.
        if let Err(error) = unsafe { UnhookWindowsHookEx(self.0) } {
            eprintln!("could not remove the keyboard hook: {error}");
        }
    }
}

/// Installs the hook and processes messages until the thread is told to quit.
///
/// With `acting` false every key passes through and the rules are only
/// reported. With `watching` true, focus and selection events are reported too.
pub fn run(acting: bool, watching: bool, sender: SyncSender<Message>) -> windows::core::Result<()> {
    let _events = watching
        .then(|| watch::install(sender.clone()))
        .transpose()?;

    STATE.set(Some(State {
        interceptor: Interceptor::new(true),
        preview_visible: false,
        acting,
        sender,
    }));

    // SAFETY: a null name asks for the module of this executable.
    let module = unsafe { GetModuleHandleW(PCWSTR::null()) }?;
    // SAFETY: `keyboard_proc` has the signature Windows expects and lives as
    // long as the program. Thread id zero makes the hook system-wide.
    let handle = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            Some(HINSTANCE::from(module)),
            0,
        )
    }?;
    let _hook = Hook(handle);

    let mut message = MSG::default();
    loop {
        // SAFETY: `message` is writable for the duration of the call.
        let result = unsafe { GetMessageW(&mut message, None, 0, 0) };
        match result.0 {
            0 => return Ok(()),
            -1 => return Err(windows::core::Error::from_thread()),
            _ => {
                // SAFETY: `message` was just filled by `GetMessageW`.
                unsafe { DispatchMessageW(&message) };
            }
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let down = match wparam.0 as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        // SAFETY: for `HC_ACTION`, Windows passes a pointer to a
        // `KBDLLHOOKSTRUCT` that stays valid during this call.
        let data = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if let Some(down) = down
            && handle(data.vkCode, down, data.time)
        {
            // A non-zero result stops the key from going further.
            return LRESULT(1);
        }
    }
    // SAFETY: forwards the unchanged arguments, as every hook must.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Returns whether the key must be swallowed. Must not panic or block.
fn handle(virtual_key: u32, down: bool, time_ms: u32) -> bool {
    let key = Key::from_virtual_key(virtual_key);
    if key == Key::Other {
        return false;
    }
    STATE.with(|cell| {
        let Ok(mut state) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(state) = state.as_mut() else {
            return false;
        };

        let event = KeyEvent {
            key,
            down,
            modifiers: modifiers(),
            time_ms,
        };
        let watched = key != Key::Character;
        let info = (watched && down).then(focus::capture);
        let decision = state
            .interceptor
            .on_key(event, || info.is_some_and(|info| info.is_file_view()));

        let preview_was_visible = state.preview_visible;
        // There is no preview window yet, so its visibility is simulated.
        match decision.action {
            Some(Action::TogglePreview) => state.preview_visible = !state.preview_visible,
            Some(Action::ClosePreview) => state.preview_visible = false,
            Some(Action::Previous | Action::Next) | None => {}
        }
        state.interceptor.set_preview_visible(state.preview_visible);

        if let Some(focus) = info.filter(|info| info.surface() != Surface::Other) {
            let report = KeyReport {
                key,
                modifiers: event.modifiers,
                focus,
                decision,
                preview_was_visible,
                acting: state.acting,
            };
            // A full queue drops the report; the hook must never wait.
            if let Err(TrySendError::Disconnected(_)) = state.sender.try_send(Message::Key(report))
            {
                // Nobody is left to act on keys, so stop taking them.
                state.interceptor.set_enabled(false);
                return false;
            }
        }

        state.acting && decision.swallow
    })
}

fn modifiers() -> Modifiers {
    let held = |key: VIRTUAL_KEY| {
        // SAFETY: reads global key state; any key code is accepted.
        let state = unsafe { GetAsyncKeyState(i32::from(key.0)) };
        // The high bit is set while the key is down.
        state < 0
    };
    Modifiers {
        ctrl: held(VK_CONTROL),
        alt: held(VK_MENU),
        shift: held(VK_SHIFT),
        win: held(VK_LWIN) || held(VK_RWIN),
    }
}
