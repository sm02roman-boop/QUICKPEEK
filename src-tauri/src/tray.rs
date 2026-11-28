//! The icon in the notification area: the only visible part while idle.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use qp_core::controller::Event;
use qp_core::settings::{self, Settings};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Manager};

use crate::shared::Shared;

pub fn create(
    app: &App,
    shared: &Arc<Shared>,
    preferences: Settings,
    settings_path: Option<PathBuf>,
) -> tauri::Result<()> {
    let shortcut = CheckMenuItem::with_id(
        app,
        "shortcut",
        "Spacebar shortcut",
        true,
        preferences.shortcut_enabled,
        None::<&str>,
    )?;
    let about = MenuItem::with_id(app, "about", "About QuickPeek", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let exit = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&shortcut, &about, &separator, &exit])?;

    let state = Arc::clone(shared);
    let preferences = Mutex::new(preferences);
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("QuickPeek")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "shortcut" => {
                let enabled = shortcut.is_checked().unwrap_or(true);
                state.controls.set_enabled(enabled);
                if !enabled {
                    state.send(Event::Close);
                }
                let mut preferences = preferences.lock().unwrap_or_else(PoisonError::into_inner);
                preferences.shortcut_enabled = enabled;
                if let Some(path) = &settings_path
                    && let Err(error) = settings::save(path, &preferences)
                {
                    log::error!("{error}");
                }
            }
            "about" => state.send(Event::Welcome { problem: None }),
            "exit" => app.exit(0),
            other => log::warn!("unknown menu item {other}"),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                tray.app_handle()
                    .state::<Arc<Shared>>()
                    .send(Event::Welcome { problem: None });
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
