//! QuickPeek: connects the keyboard hook, the preview behaviour, the tray icon
//! and the preview window. The rules themselves are in `qp-core`.

mod commands;
mod payload;
mod platform;
mod protocol;
mod runtime;
mod shared;
mod sign_in;
mod tray;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread;

use qp_core::controller::Event;
use qp_core::settings::{self, Settings, Source};
use qp_win::controls::Controls;
use qp_win::focus_info::FocusInfo;
use qp_win::startup;
use tauri::{App, Manager, RunEvent, WindowEvent};

use crate::shared::Shared;

/// The label of the preview window.
const WINDOW: &str = "preview";

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        // Must be first: a second copy would install a second keyboard hook.
        .plugin(tauri_plugin_single_instance::init(|app, arguments, cwd| {
            if let Some(shared) = app.try_state::<Arc<Shared>>()
                && let Some(request) = request_from(
                    arguments.into_iter().skip(1).map(OsString::from),
                    Path::new(&cwd),
                )
            {
                shared.send(request);
            }
        }))
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol("qp", |context, request, responder| {
            let app = context.app_handle().clone();
            // Reading a file must not block the interface.
            thread::spawn(move || {
                let response = match app.try_state::<Arc<Shared>>() {
                    Some(shared) => protocol::respond(&shared, &request),
                    None => {
                        log::error!("a file was requested before start-up finished");
                        tauri::http::Response::new(Vec::new())
                    }
                };
                responder.respond(response);
            });
        })
        .invoke_handler(tauri::generate_handler![
            commands::current_preview,
            commands::preview_ready,
            commands::close_preview,
            commands::step,
            commands::open_current,
        ])
        .on_window_event(|window, event| {
            // Alt+F4 hides the preview; only the tray menu ends the program.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if let Some(shared) = window.try_state::<Arc<Shared>>() {
                    shared.send(Event::Close);
                }
            }
        })
        .setup(|app| setup(app))
        .build(tauri::generate_context!())?
        .run(|_, event| {
            if let RunEvent::Exit = event {
                log::info!("QuickPeek stopped");
            }
        });
    Ok(())
}

fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    log::info!("QuickPeek {} starting", env!("CARGO_PKG_VERSION"));

    let settings_path = app
        .path()
        .app_config_dir()
        .map(|directory| directory.join("settings.json"))
        .inspect_err(|error| log::error!("no settings folder: {error}"))
        .ok();
    let preferences = load_settings(settings_path.as_deref());

    let (events, receiver) = channel::<Event<FocusInfo>>();
    let controls = Arc::new(Controls::new(preferences.shortcut_enabled));
    let shared = Arc::new(Shared::new(events, controls));
    app.manage(Arc::clone(&shared));

    let platform = platform::AppPlatform::new(
        app.handle().clone(),
        Arc::clone(&shared),
        preferences.preview_size,
    );
    runtime::start_controller(receiver, platform)?;
    tray::create(app, &shared, preferences, settings_path)?;
    runtime::start_keyboard(&shared)?;

    let directory = std::env::current_dir().unwrap_or_default();
    if let Some(request) = request_from(std::env::args_os().skip(1), &directory) {
        shared.send(request);
    }
    Ok(())
}

fn load_settings(path: Option<&Path>) -> Settings {
    let Some(path) = path else {
        return Settings::default();
    };
    match settings::load(path) {
        Ok((preferences, Source::Recovered { reason, .. })) => {
            log::warn!("settings were damaged and have been reset: {reason}");
            preferences
        }
        Ok((preferences, _)) => preferences,
        Err(error) => {
            log::error!("{error}");
            Settings::default()
        }
    }
}

/// `QuickPeek <file>` previews that file; without a file the welcome screen is
/// shown. When Windows starts the program at sign-in, nothing is shown.
fn request_from(
    mut arguments: impl Iterator<Item = OsString>,
    directory: &Path,
) -> Option<Event<FocusInfo>> {
    match arguments.next() {
        Some(argument) if argument == startup::STARTUP_ARGUMENT => None,
        Some(file) => {
            let file = PathBuf::from(file);
            Some(Event::OpenPath(if file.is_absolute() {
                file
            } else {
                directory.join(file)
            }))
        }
        None => Some(Event::Welcome { problem: None }),
    }
}
