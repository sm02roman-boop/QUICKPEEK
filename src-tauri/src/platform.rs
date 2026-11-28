//! Connects the preview behaviour to Windows and to the preview window.

use std::path::Path;
use std::sync::Arc;

use qp_core::controller::{Content, Item, Platform, Preview};
use qp_core::settings::PreviewSize;
use qp_win::focus_info::FocusInfo;
use tauri::{AppHandle, Emitter};

use crate::WINDOW;
use crate::payload::Payload;
use crate::shared::{ServedFile, Shared};

#[derive(Debug)]
pub struct AppPlatform {
    app: AppHandle,
    shared: Arc<Shared>,
    max_size: PreviewSize,
}

impl AppPlatform {
    pub fn new(app: AppHandle, shared: Arc<Shared>, max_size: PreviewSize) -> Self {
        Self {
            app,
            shared,
            max_size,
        }
    }

    fn emit(&self, payload: Option<&Payload>) {
        if let Err(error) = self.app.emit_to(WINDOW, "preview", payload) {
            log::error!("cannot update the preview window: {error}");
        }
    }
}

impl Platform for AppPlatform {
    type Origin = FocusInfo;

    fn selected(&mut self, origin: &FocusInfo) -> Result<Option<Item>, String> {
        system::selected(origin)
    }

    fn select_neighbour(&mut self, origin: &FocusInfo, forward: bool) -> Result<(), String> {
        system::select_neighbour(origin, forward)
    }

    fn present(&mut self, preview: &Preview) {
        // Only the kind of content is logged, never names or paths.
        if let Content::Item(description) = &preview.content {
            log::info!("presenting {:?}", description.view);
        }
        let payload = Payload::new(preview);
        let file = match (&preview.file, &preview.content) {
            (Some(path), Content::Item(description)) => description.mime.map(|mime| ServedFile {
                token: preview.token.clone(),
                path: path.clone(),
                mime,
            }),
            _ => None,
        };
        self.shared.publish(Some(payload.clone()), file);
        self.emit(Some(&payload));
    }

    fn show(&mut self, origin: Option<&FocusInfo>, content: Option<(u32, u32)>, activate: bool) {
        if let Some((width, height)) = content {
            // Names and paths stay out of the log.
            log::info!("preview ready {width}x{height}");
        }
        let origin = origin.map(|focus| focus.foreground);
        system::show(&self.app, origin, content, self.max_size, activate);
    }

    fn hide(&mut self, origin: Option<&FocusInfo>) {
        let origin = origin.map(|focus| focus.foreground);
        system::hide(&self.app, origin);
        log::info!("preview hidden");
        // Drop the picture and revoke access to the file.
        self.shared.publish(None, None);
        self.emit(None);
    }

    fn open(&mut self, path: &Path) -> Result<(), String> {
        system::open(path)
    }

    fn set_following(&mut self, following: bool) {
        self.shared.controls.set_preview_visible(following);
    }

    fn new_token(&mut self) -> String {
        let mut bytes = [0u8; 16];
        // Without randomness tokens could be guessed; that is not worth running.
        getrandom::fill(&mut bytes).expect("the system random generator works");
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn warn(&mut self, message: &str) {
        log::warn!("{message}");
    }
}

#[cfg(windows)]
mod system {
    use std::path::{Path, PathBuf};

    use qp_core::controller::Item;
    use qp_core::layout;
    use qp_core::settings::PreviewSize;
    use qp_win::explorer::{self, Apartment, Error};
    use qp_win::focus_info::FocusInfo;
    use qp_win::{shell, window};
    use tauri::{AppHandle, Manager};

    use crate::WINDOW;

    // COM is entered for one request at a time, so the controller thread can
    // sleep without having to process window messages.

    pub fn selected(origin: &FocusInfo) -> Result<Option<Item>, String> {
        let apartment = Apartment::enter().map_err(|error| error.to_string())?;
        let item = explorer::active_view(&apartment, origin)
            .and_then(|view| view.first_selected())
            .map_err(|error| error.to_string())?;
        Ok(item.map(|item| match item.path {
            Some(path) => Item::Path(PathBuf::from(path)),
            None => Item::Virtual(item.name),
        }))
    }

    pub fn select_neighbour(origin: &FocusInfo, forward: bool) -> Result<(), String> {
        let apartment = Apartment::enter().map_err(|error| error.to_string())?;
        let moved = explorer::active_view(&apartment, origin)
            .and_then(|view| view.select_neighbour(forward));
        match moved {
            Ok(_) | Err(Error::NothingToSelect) => Ok(()),
            Err(error) => Err(error.to_string()),
        }
    }

    pub fn open(path: &Path) -> Result<(), String> {
        let _apartment = Apartment::enter().map_err(|error| error.to_string())?;
        shell::open(path)
    }

    /// Window calls are made on the thread that owns the window.
    fn with_window(app: &AppHandle, action: impl FnOnce(isize) + Send + 'static) {
        let Some(preview) = app.get_webview_window(WINDOW) else {
            log::error!("the preview window is missing");
            return;
        };
        let result = app.run_on_main_thread(move || match preview.hwnd() {
            Ok(handle) => action(handle.0 as isize),
            Err(error) => log::error!("no window handle: {error}"),
        });
        if let Err(error) = result {
            log::error!("cannot reach the window thread: {error}");
        }
    }

    pub fn show(
        app: &AppHandle,
        origin: Option<isize>,
        content: Option<(u32, u32)>,
        max_size: PreviewSize,
        activate: bool,
    ) {
        let Some(monitor) = window::monitor_for(origin) else {
            log::error!("cannot find the monitor");
            return;
        };
        let rect = layout::window_rect(content, max_size, monitor.work_area, monitor.scale);
        with_window(app, move |handle| {
            if let Err(error) = window::show(handle, rect, activate) {
                log::error!("cannot show the preview: {error}");
            }
        });
    }

    pub fn hide(app: &AppHandle, origin: Option<isize>) {
        with_window(app, move |handle| window::hide(handle, origin));
    }
}

/// Lets the program be built and checked on other systems. QuickPeek only works
/// on Windows.
#[cfg(not(windows))]
mod system {
    use std::path::Path;

    use qp_core::controller::Item;
    use qp_core::settings::PreviewSize;
    use qp_win::focus_info::FocusInfo;
    use tauri::{AppHandle, Manager};

    use crate::WINDOW;

    const UNSUPPORTED: &str = "File Explorer is only available on Windows";

    pub fn selected(_: &FocusInfo) -> Result<Option<Item>, String> {
        Err(UNSUPPORTED.into())
    }

    pub fn select_neighbour(_: &FocusInfo, _: bool) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }

    pub fn open(_: &Path) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }

    pub fn show(app: &AppHandle, _: Option<isize>, _: Option<(u32, u32)>, _: PreviewSize, _: bool) {
        if let Some(window) = app.get_webview_window(WINDOW)
            && let Err(error) = window.show()
        {
            log::error!("cannot show the preview: {error}");
        }
    }

    pub fn hide(app: &AppHandle, _: Option<isize>) {
        if let Some(window) = app.get_webview_window(WINDOW)
            && let Err(error) = window.hide()
        {
            log::error!("cannot hide the preview: {error}");
        }
    }
}
