//! The "Start with Windows" choice for this copy of the program.

#[cfg(windows)]
mod system {
    use qp_win::startup;

    const NAME: &str = "QuickPeek";

    fn this_command() -> Result<String, String> {
        let executable = std::env::current_exe().map_err(|error| error.to_string())?;
        Ok(startup::command(&executable.to_string_lossy()))
    }

    /// Whether Windows is set to start the program, or `None` if that cannot
    /// be read. An entry left by a copy in another folder is pointed here.
    pub fn refresh() -> Option<bool> {
        match startup::registered(NAME) {
            Ok(None) => Some(false),
            Ok(Some(registered)) => {
                match this_command() {
                    Ok(wanted) if wanted != registered => {
                        if let Err(error) = startup::set(NAME, Some(&wanted)) {
                            log::error!("cannot update the start-up entry: {error}");
                        }
                    }
                    Ok(_) => {}
                    Err(error) => log::error!("cannot find the program: {error}"),
                }
                Some(true)
            }
            Err(error) => {
                log::error!("cannot read the start-up entry: {error}");
                None
            }
        }
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let command = enabled.then(this_command).transpose()?;
        startup::set(NAME, command.as_deref()).map_err(|error| error.to_string())
    }
}

#[cfg(not(windows))]
mod system {
    pub fn refresh() -> Option<bool> {
        None
    }

    pub fn set(_: bool) -> Result<(), String> {
        Err("starting with the system is only available on Windows".into())
    }
}

pub use system::{refresh, set};
