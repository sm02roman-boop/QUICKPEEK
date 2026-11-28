//! Placing and showing the preview window without taking the keyboard away from
//! Explorer.
//!
//! All coordinates are physical pixels.

use qp_core::layout::Rect;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, HWND_TOPMOST, IsIconic, IsWindow, SW_HIDE, SW_RESTORE, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SetForegroundWindow, SetWindowPos, ShowWindow,
};

#[derive(Debug, Clone, Copy)]
pub struct Monitor {
    /// The screen without the taskbar.
    pub work_area: Rect,
    /// 1.0 at 100 % display scaling.
    pub scale: f64,
}

fn handle(window: isize) -> HWND {
    HWND(window as *mut _)
}

/// The monitor showing `window`, or the one in front when there is none.
pub fn monitor_for(window: Option<isize>) -> Option<Monitor> {
    let window = match window {
        Some(window) => handle(window),
        // SAFETY: takes no arguments; may return a null handle.
        None => unsafe { GetForegroundWindow() },
    };
    // SAFETY: any handle is accepted; the nearest monitor is always returned.
    let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };

    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    // SAFETY: `info` is writable and its size field is set.
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return None;
    }

    let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
    // SAFETY: both outputs are writable integers.
    let dpi = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) };
    let dpi = if dpi.is_ok() { dpi_x } else { 96 };

    let area = info.rcWork;
    Some(Monitor {
        work_area: Rect {
            x: area.left,
            y: area.top,
            width: area.right - area.left,
            height: area.bottom - area.top,
        },
        scale: f64::from(dpi) / 96.0,
    })
}

/// Puts `window` at `rect`, above other windows, and makes it visible.
///
/// With `activate` false the keyboard stays where it is.
pub fn show(window: isize, rect: Rect, activate: bool) -> windows::core::Result<()> {
    let window = handle(window);
    // SAFETY: any handle value may be tested.
    if unsafe { IsIconic(window) }.as_bool() {
        // SAFETY: the handle belongs to this program's preview window.
        let _was_visible = unsafe { ShowWindow(window, SW_RESTORE) };
    }
    // Applied twice: moving to a monitor with another scale can make the window
    // resize itself after the first call.
    for _ in 0..2 {
        // SAFETY: as above.
        unsafe {
            SetWindowPos(
                window,
                Some(HWND_TOPMOST),
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        }?;
    }
    if activate {
        // Windows may refuse this; the window is still shown on top.
        // SAFETY: as above.
        let _activated = unsafe { SetForegroundWindow(window) };
    }
    Ok(())
}

/// Hides `window`. If it had the keyboard, `return_to` gets it back.
pub fn hide(window: isize, return_to: Option<isize>) {
    let window = handle(window);
    // SAFETY: takes no arguments.
    let was_in_front = unsafe { GetForegroundWindow() } == window;
    // SAFETY: the handle belongs to this program's preview window.
    let _was_visible = unsafe { ShowWindow(window, SW_HIDE) };

    let Some(previous) = return_to.map(handle).filter(|_| was_in_front) else {
        return;
    };
    // SAFETY: any handle value may be tested.
    if unsafe { IsWindow(Some(previous)) }.as_bool() {
        // SAFETY: the handle was just confirmed to name a window.
        let _activated = unsafe { SetForegroundWindow(previous) };
    }
}
