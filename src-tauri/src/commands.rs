//! What the interface may ask for. Each command only forwards a request to the
//! preview controller; none takes a path.

use std::sync::Arc;

use qp_core::controller::Event;
use tauri::State;

use crate::payload::Payload;
use crate::shared::Shared;

/// The current content, for an interface that loaded after it was sent.
#[tauri::command]
pub fn current_preview(shared: State<'_, Arc<Shared>>) -> Option<Payload> {
    shared.latest()
}

#[tauri::command]
pub fn preview_ready(
    shared: State<'_, Arc<Shared>>,
    token: String,
    width: Option<u32>,
    height: Option<u32>,
) {
    shared.send(Event::Ready {
        token,
        size: width.zip(height),
    });
}

#[tauri::command]
pub fn close_preview(shared: State<'_, Arc<Shared>>) {
    shared.send(Event::Close);
}

#[tauri::command]
pub fn step(shared: State<'_, Arc<Shared>>, forward: bool) {
    shared.send(Event::Step(forward));
}

#[tauri::command]
pub fn open_current(shared: State<'_, Arc<Shared>>) {
    shared.send(Event::OpenCurrent);
}
