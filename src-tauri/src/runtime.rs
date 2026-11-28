//! The background threads: the keyboard hook and the preview controller.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::Instant;

use qp_core::controller::{Controller, Event};
use qp_win::focus_info::FocusInfo;

use crate::platform::AppPlatform;
use crate::shared::Shared;

/// Runs the controller until every sender is gone. It sleeps until an event
/// arrives; it only wakes on a timer while a preview is visible.
pub fn start_controller(
    events: Receiver<Event<FocusInfo>>,
    platform: AppPlatform,
) -> std::io::Result<()> {
    thread::Builder::new()
        .name("preview-controller".into())
        .spawn(move || {
            let mut controller = Controller::new(platform);
            loop {
                let event = match controller.next_wake(Instant::now()) {
                    None => match events.recv() {
                        Ok(event) => event,
                        Err(_) => return,
                    },
                    Some(wait) => match events.recv_timeout(wait) {
                        Ok(event) => event,
                        Err(RecvTimeoutError::Timeout) => Event::Tick,
                        Err(RecvTimeoutError::Disconnected) => return,
                    },
                };
                controller.handle(event, Instant::now());
            }
        })?;
    Ok(())
}

/// Starts watching the keyboard. A failure is reported on the welcome screen.
#[cfg(windows)]
pub fn start_keyboard(shared: &Arc<Shared>) -> std::io::Result<()> {
    use std::sync::mpsc::sync_channel;

    use qp_core::keys::Action;
    use qp_win::hook::{self, Message};

    let (sender, reports) = sync_channel(64);

    let target = Arc::clone(shared);
    thread::Builder::new()
        .name("key-forwarder".into())
        .spawn(move || {
            for message in reports {
                let Message::Key(report) = message else {
                    continue;
                };
                let event = match report.decision.action {
                    Some(Action::TogglePreview) => Event::Toggle(report.focus),
                    Some(Action::ClosePreview) => Event::Close,
                    Some(Action::Previous) => Event::StepFrom(report.focus, false),
                    Some(Action::Next) => Event::StepFrom(report.focus, true),
                    None => continue,
                };
                target.send(event);
            }
        })?;

    let target = Arc::clone(shared);
    thread::Builder::new()
        .name("keyboard-hook".into())
        .spawn(move || {
            log::info!("keyboard hook starting");
            if let Err(error) = hook::run(true, false, Arc::clone(&target.controls), sender) {
                log::error!("the keyboard hook failed: {error}");
                target.send(Event::Welcome {
                    problem: Some(format!("The Space shortcut could not start: {error}")),
                });
            }
        })?;
    Ok(())
}

#[cfg(not(windows))]
pub fn start_keyboard(_: &Arc<Shared>) -> std::io::Result<()> {
    log::warn!("the keyboard shortcut is only available on Windows");
    Ok(())
}
