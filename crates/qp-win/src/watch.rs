//! Reports Windows focus and selection events from Explorer and the desktop, to
//! find out which of them can drive "preview follows the selection".

use std::cell::RefCell;
use std::sync::mpsc::SyncSender;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_FOCUS, EVENT_OBJECT_SELECTIONWITHIN, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS,
};

use crate::focus;
use crate::focus_info::{ClassName, Surface};
use crate::hook::Message;

#[derive(Debug, Clone, Copy)]
pub struct WindowEvent {
    pub event: u32,
    pub class: ClassName,
    pub object: i32,
    pub child: i32,
}

impl WindowEvent {
    pub fn name(&self) -> &'static str {
        match self.event {
            0x8005 => "focus",
            0x8006 => "selection",
            0x8007 => "selection add",
            0x8008 => "selection remove",
            0x8009 => "selection within",
            _ => "other",
        }
    }
}

thread_local! {
    static SENDER: RefCell<Option<SyncSender<Message>>> = const { RefCell::new(None) };
}

/// Stops the event hook when dropped.
#[derive(Debug)]
pub struct EventHook(HWINEVENTHOOK);

impl Drop for EventHook {
    fn drop(&mut self) {
        // SAFETY: the handle came from `SetWinEventHook`, is released once and
        // on the thread that created it (the type is not `Send`).
        if !unsafe { UnhookWinEvent(self.0) }.as_bool() {
            eprintln!("could not remove the window event hook");
        }
    }
}

/// Starts reporting events. The calling thread must run a message loop.
pub fn install(sender: SyncSender<Message>) -> windows::core::Result<EventHook> {
    SENDER.set(Some(sender));
    // SAFETY: `event_proc` has the expected signature and lives as long as the
    // program. Out-of-context delivery needs no module handle.
    let handle = unsafe {
        SetWinEventHook(
            EVENT_OBJECT_FOCUS,
            EVENT_OBJECT_SELECTIONWITHIN,
            None,
            Some(event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if handle.0.is_null() {
        return Err(windows::core::Error::from_thread());
    }
    Ok(EventHook(handle))
}

unsafe extern "system" fn event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    let (_, foreground) = focus::foreground();
    if Surface::of(foreground.as_str()) == Surface::Other {
        return;
    }
    let report = WindowEvent {
        event,
        class: focus::class_name(window),
        object,
        child,
    };
    SENDER.with(|cell| {
        if let Ok(sender) = cell.try_borrow()
            && let Some(sender) = sender.as_ref()
        {
            // Dropping an event is better than stalling the message loop.
            let _ = sender.try_send(Message::Window(report));
        }
    });
}
