//! The icon in the notification area: the only visible part while idle.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use qp_core::controller::Event;
use qp_core::settings::{self, Settings};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, Manager};

use crate::shared::Shared;
use crate::sign_in;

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
    // The registry decides whether Windows starts the program, so it is read
    // rather than remembered.
    let at_sign_in = sign_in::refresh();
    let startup = CheckMenuItem::with_id(
        app,
        "startup",
        "Start with Windows",
        at_sign_in.is_some(),
        at_sign_in.unwrap_or(false),
        None::<&str>,
    )?;
    let about = MenuItem::with_id(app, "about", "About QuickPeek", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let exit = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&shortcut, &startup, &about, &separator, &exit])?;

    let state = Arc::clone(shared);
    let preferences = Mutex::new(preferences);
    let remember = move |change: &dyn Fn(&mut Settings)| {
        let mut preferences = preferences.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut preferences);
        if let Some(path) = &settings_path
            && let Err(error) = settings::save(path, &preferences)
        {
            log::error!("{error}");
        }
    };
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
                remember(&|preferences| preferences.shortcut_enabled = enabled);
            }
            "startup" => {
                let wanted = startup.is_checked().unwrap_or(false);
                match sign_in::set(wanted) {
                    Ok(()) => remember(&|preferences| preferences.launch_at_startup = wanted),
                    Err(error) => {
                        log::error!("cannot change starting with Windows: {error}");
                        // The mark must keep showing what is really set.
                        if let Err(error) = startup.set_checked(!wanted) {
                            log::error!("cannot update the menu: {error}");
                        }
                    }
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
