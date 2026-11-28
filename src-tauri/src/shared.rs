//! State reached from several threads.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use qp_core::controller::Event;
use qp_win::controls::Controls;
use qp_win::focus_info::FocusInfo;

use crate::payload::Payload;

/// The one file the interface may read right now.
#[derive(Debug, Clone)]
pub struct ServedFile {
    pub token: String,
    pub path: PathBuf,
    pub mime: &'static str,
}

#[derive(Debug)]
pub struct Shared {
    pub events: Sender<Event<FocusInfo>>,
    pub controls: Arc<Controls>,
    served: Mutex<Option<ServedFile>>,
    latest: Mutex<Option<Payload>>,
    interface_seen: AtomicBool,
}

/// A panic elsewhere must not take the preview down with it; the data here is
/// replaced as a whole, so it is never half-written.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub fn new(events: Sender<Event<FocusInfo>>, controls: Arc<Controls>) -> Self {
        Self {
            events,
            controls,
            served: Mutex::new(None),
            latest: Mutex::new(None),
            interface_seen: AtomicBool::new(false),
        }
    }

    pub fn send(&self, event: Event<FocusInfo>) {
        if self.events.send(event).is_err() {
            log::error!("the preview controller has stopped");
        }
    }

    pub fn publish(&self, payload: Option<Payload>, file: Option<ServedFile>) {
        *lock(&self.served) = file;
        *lock(&self.latest) = payload;
    }

    /// The file for `token`, if that preview is still current.
    pub fn served(&self, token: &str) -> Option<ServedFile> {
        lock(&self.served)
            .as_ref()
            .filter(|file| file.token == token)
            .cloned()
    }

    pub fn latest(&self) -> Option<Payload> {
        if !self.interface_seen.swap(true, Ordering::SeqCst) {
            log::info!("interface ready");
        }
        lock(&self.latest).clone()
    }
}
