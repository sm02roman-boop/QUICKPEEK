//! Diagnostic tool for the Explorer validation spike (`docs/SPIKE.md`).

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!(
        "qp-probe only runs on Windows.\n\n{}",
        qp_win::options::USAGE
    );
    std::process::ExitCode::from(2)
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    windows_probe::main()
}

#[cfg(windows)]
mod windows_probe {
    use std::fs::{File, OpenOptions};
    use std::io::Write;
    use std::process::ExitCode;
    use std::sync::Arc;
    use std::sync::mpsc::{Receiver, RecvTimeoutError, sync_channel};
    use std::thread;
    use std::time::{Duration, Instant};

    use qp_core::keys::Action;
    use qp_win::controls::Controls;
    use qp_win::explorer::{self, Apartment, Error, Selection};
    use qp_win::focus;
    use qp_win::focus_info::FocusInfo;
    use qp_win::hook::{self, Message};
    use qp_win::options::{Options, USAGE};
    use qp_win::report::KeyReport;
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, MSG, PM_REMOVE, PeekMessageW};

    /// Time for Explorer to react to a key before the selection is read.
    const SETTLE: Duration = Duration::from_millis(150);
    /// How often the worker processes window messages while idle.
    const PUMP_INTERVAL: Duration = Duration::from_millis(50);

    struct Log {
        file: File,
        start: Instant,
        failed: bool,
    }

    impl Log {
        fn line(&mut self, text: &str) {
            let entry = format!("[{:9.3}] {text}", self.start.elapsed().as_secs_f64());
            println!("{entry}");
            if let Err(error) = writeln!(self.file, "{entry}") {
                // Say so once; the console output is still complete.
                if !self.failed {
                    eprintln!("cannot write the log file: {error}");
                    self.failed = true;
                }
            }
        }
    }

    pub fn main() -> ExitCode {
        let options = match Options::parse(std::env::args_os().skip(1)) {
            Ok(options) => options,
            Err(message) => {
                eprintln!("{message}\n\n{USAGE}");
                return ExitCode::from(2);
            }
        };
        if options.help {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&options.log);
        let mut log = match file {
            Ok(file) => Log {
                file,
                start: Instant::now(),
                failed: false,
            },
            Err(error) => {
                eprintln!("cannot open {}: {error}", options.log.display());
                return ExitCode::FAILURE;
            }
        };

        let mode = if options.act {
            "ACT: Space, Esc, Left and Right are intercepted in the file list"
        } else {
            "OBSERVE: every key passes through"
        };
        log.line(&format!(
            "qp-probe {} started. {mode}.",
            env!("CARGO_PKG_VERSION")
        ));
        log.line(&format!(
            "Log: {}. It contains names of selected files. Ctrl+C stops.",
            options.log.display()
        ));

        let (sender, receiver) = sync_channel(256);
        // The worker has no shutdown path of its own: it ends with the process.
        thread::spawn(move || work(&receiver, log));

        // There is no preview window, so its visibility follows the keys.
        let controls = Arc::new(Controls::new(true));
        match hook::run(options.act, options.watch, controls, sender) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("could not run the keyboard hook: {error}");
                ExitCode::FAILURE
            }
        }
    }

    fn work(receiver: &Receiver<Message>, mut log: Log) {
        let apartment = match Apartment::enter() {
            Ok(apartment) => apartment,
            Err(error) => {
                log.line(&error.to_string());
                std::process::exit(1);
            }
        };
        // Set by a selection event; read once events pause.
        let mut selection_changed = false;
        loop {
            match receiver.recv_timeout(PUMP_INTERVAL) {
                Ok(Message::Key(report)) => handle_key(&apartment, &report, &mut log),
                Ok(Message::Window(event)) => {
                    log.line(&format!(
                        "event: {} on {} (object {}, child {})",
                        event.name(),
                        event.class.as_str(),
                        event.object,
                        event.child
                    ));
                    selection_changed |= event.name() != "focus";
                }
                Err(RecvTimeoutError::Timeout) => {
                    if std::mem::take(&mut selection_changed) {
                        report_selection(&apartment, &focus::capture(), &mut log);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
            pump_messages();
        }
    }

    fn handle_key(apartment: &Apartment, report: &KeyReport, log: &mut Log) {
        log.line(&report.describe());

        let direction = match report.decision.action {
            Some(Action::Next) => Some(true),
            Some(Action::Previous) => Some(false),
            _ => None,
        };
        match direction.filter(|_| report.acting) {
            Some(forward) => {
                let moved = explorer::active_view(apartment, &report.focus)
                    .and_then(|view| view.select_neighbour(forward));
                match moved {
                    Ok((from, to, count)) => {
                        log.line(&format!("  moved from item {from} to {to} of {count}"));
                    }
                    Err(error) => log.line(&format!("  could not move: {error}")),
                }
            }
            None => thread::sleep(SETTLE),
        }
        report_selection(apartment, &report.focus, log);
    }

    fn report_selection(apartment: &Apartment, focus: &FocusInfo, log: &mut Log) {
        let started = Instant::now();
        let view = match explorer::active_view(apartment, focus) {
            Ok(view) => view,
            // Events also arrive while other windows take over; not an error.
            Err(Error::NotExplorer) => return,
            Err(error) => {
                log.line(&format!("  {error}"));
                return;
            }
        };
        let matched = view
            .matched
            .map_or_else(|| "desktop".to_owned(), |matched| format!("{matched:?}"));
        log.line(&format!(
            "  view: {matched}, found in {} ms",
            started.elapsed().as_millis()
        ));
        describe_selection("IFolderView", view.selection_from_folder_view(), log);
        describe_selection("DataObject", view.selection_from_data_object(), log);
    }

    fn describe_selection(method: &str, selection: Result<Selection, Error>, log: &mut Log) {
        match selection {
            Ok(selection) => {
                log.line(&format!("  {method}: {} selected", selection.total));
                for item in selection.items {
                    let path = item.path.as_deref().unwrap_or("(not a file-system item)");
                    log.line(&format!("    {} | {path}", item.name));
                }
            }
            Err(error) => log.line(&format!("  {method}: {error}")),
        }
    }

    /// A single-threaded apartment must keep handling window messages.
    fn pump_messages() {
        let mut message = MSG::default();
        // SAFETY: `message` is writable for the duration of the call.
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            // SAFETY: `message` was just filled by `PeekMessageW`.
            unsafe { DispatchMessageW(&message) };
        }
    }
}
