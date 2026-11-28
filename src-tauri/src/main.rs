// A release build is a tray program without a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    match quickpeek_lib::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("QuickPeek could not start: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
