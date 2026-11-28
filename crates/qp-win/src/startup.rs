//! Starting with Windows, through the current user's `Run` registry key. It
//! needs no administrator rights.
//!
//! Windows can also disable such an entry from Task Manager. That is recorded
//! elsewhere and is not read here.

/// Tells the program it was started by Windows, so it stays in the tray.
pub const STARTUP_ARGUMENT: &str = "--startup";

/// The command Windows runs at sign-in for the program at `executable`.
pub fn command(executable: &str) -> String {
    // Quotes keep a path with spaces in one piece.
    format!("\"{executable}\" {STARTUP_ARGUMENT}")
}

#[cfg(windows)]
pub use registry::{registered, set};

#[cfg(windows)]
mod registry {
    use std::ffi::c_void;

    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };
    use windows::core::{Error, HSTRING, PCWSTR, Result, w};

    const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

    /// The command registered under `name`, if there is one.
    pub fn registered(name: &str) -> Result<Option<String>> {
        let name = HSTRING::from(name);
        let mut bytes = 0u32;
        // SAFETY: with no data pointer, only the needed size is written to
        // `bytes`, which lives through the call.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                RUN,
                &name,
                RRF_RT_REG_SZ,
                None,
                None,
                Some(&mut bytes),
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if status != ERROR_SUCCESS {
            return Err(Error::from_hresult(status.to_hresult()));
        }

        let mut text = vec![0u16; (bytes as usize).div_ceil(2)];
        // SAFETY: `text` holds at least `bytes` bytes, the size passed in.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                RUN,
                &name,
                RRF_RT_REG_SZ,
                None,
                Some(text.as_mut_ptr().cast::<c_void>()),
                Some(&mut bytes),
            )
        };
        if status != ERROR_SUCCESS {
            return Err(Error::from_hresult(status.to_hresult()));
        }
        text.truncate(bytes as usize / 2);
        while text.last() == Some(&0) {
            text.pop();
        }
        Ok(Some(String::from_utf16_lossy(&text)))
    }

    /// Registers `command` under `name`; `None` removes the entry.
    pub fn set(name: &str, command: Option<&str>) -> Result<()> {
        let name = HSTRING::from(name);
        let status = match command {
            Some(command) => {
                let text: Vec<u16> = command.encode_utf16().chain([0]).collect();
                let bytes = u32::try_from(size_of_val(text.as_slice()))
                    .map_err(|_| Error::from(windows::Win32::Foundation::E_INVALIDARG))?;
                // SAFETY: the pointer and size describe `text`, which lives
                // through the call and ends with a zero.
                unsafe {
                    RegSetKeyValueW(
                        HKEY_CURRENT_USER,
                        RUN,
                        &name,
                        REG_SZ.0,
                        Some(text.as_ptr().cast::<c_void>()),
                        bytes,
                    )
                }
            }
            // SAFETY: both strings are valid for the duration of the call.
            None => unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, &name) },
        };
        // Removing an entry that is not there already has the wanted result.
        if status == ERROR_SUCCESS || (command.is_none() && status == ERROR_FILE_NOT_FOUND) {
            Ok(())
        } else {
            Err(Error::from_hresult(status.to_hresult()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_the_path_and_marks_the_start() {
        assert_eq!(
            command(r"C:\Program Files\QuickPeek\QuickPeek.exe"),
            r#""C:\Program Files\QuickPeek\QuickPeek.exe" --startup"#
        );
    }

    #[cfg(windows)]
    #[test]
    fn an_entry_can_be_added_read_and_removed() {
        // A name of its own, so a real installation is never touched.
        let name = format!("QuickPeekTest-{}", std::process::id());
        let wanted = command(r"C:\ছবি folder\app.exe");
        assert_eq!(registered(&name).unwrap(), None);
        set(&name, Some(&wanted)).unwrap();
        let read = registered(&name);
        set(&name, None).unwrap();
        assert_eq!(read.unwrap(), Some(wanted));
        assert_eq!(registered(&name).unwrap(), None);
        set(&name, None).unwrap();
    }
}
