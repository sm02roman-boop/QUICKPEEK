//! User preferences, stored as JSON.
//!
//! Missing fields take their default and unknown fields are ignored, so files
//! from older and newer versions load. A file that cannot be parsed is renamed
//! aside and reported; it is never silently discarded.

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use serde::{Deserialize, Serialize};

/// A real settings file is far smaller than this.
const MAX_FILE_LEN: u64 = 64 * 1024;
const UTF8_BOM: &[u8] = b"\xef\xbb\xbf";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

/// The largest preview window, in logical pixels. Each file is fitted inside
/// this box at its own aspect ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PreviewSize {
    pub width: u32,
    pub height: u32,
}

impl PreviewSize {
    pub const MIN: Self = Self {
        width: 320,
        height: 240,
    };
    pub const MAX: Self = Self {
        width: 7680,
        height: 4320,
    };

    fn clamped(self) -> Self {
        Self {
            width: self.width.clamp(Self::MIN.width, Self::MAX.width),
            height: self.height.clamp(Self::MIN.height, Self::MAX.height),
        }
    }
}

impl Default for PreviewSize {
    fn default() -> Self {
        Self {
            width: 960,
            height: 720,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub shortcut_enabled: bool,
    pub launch_at_startup: bool,
    /// Start in the tray without opening a window.
    pub start_minimized: bool,
    pub theme: Theme,
    pub preview_size: PreviewSize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut_enabled: true,
            launch_at_startup: false,
            start_minimized: true,
            theme: Theme::default(),
            preview_size: PreviewSize::default(),
        }
    }
}

/// Where loaded settings came from.
#[derive(Debug, PartialEq, Eq)]
pub enum Source {
    File,
    /// There was no file yet.
    Defaults,
    /// The file was unusable. It was moved to `backup` (replacing any earlier
    /// backup) and defaults are used.
    /// The caller should log this and tell the user.
    Recovered {
        backup: PathBuf,
        reason: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("cannot access settings at {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("cannot encode settings: {0}")]
    Encode(#[from] serde_json::Error),
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> SettingsError + '_ {
    move |source| SettingsError::Io {
        path: path.to_owned(),
        source,
    }
}

/// Loads settings from `path`.
///
/// Errors other than a missing or unparsable file (for example access denied)
/// are returned, so that a later save does not overwrite settings that were
/// merely unreadable.
pub fn load(path: &Path) -> Result<(Settings, Source), SettingsError> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok((Settings::default(), Source::Defaults));
        }
        Err(error) => return Err(io_error(path)(error)),
    };

    let mut bytes = Vec::new();
    file.take(MAX_FILE_LEN + 1)
        .read_to_end(&mut bytes)
        .map_err(io_error(path))?;

    match parse(&bytes) {
        Ok(settings) => Ok((settings, Source::File)),
        Err(reason) => {
            let backup = path.with_extension("json.bad");
            fs::rename(path, &backup).map_err(io_error(path))?;
            Ok((Settings::default(), Source::Recovered { backup, reason }))
        }
    }
}

fn parse(bytes: &[u8]) -> Result<Settings, String> {
    if bytes.len() as u64 > MAX_FILE_LEN {
        return Err(format!("file is larger than {MAX_FILE_LEN} bytes"));
    }
    // Some editors add a byte-order mark when the user edits the file.
    let json = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    let mut settings: Settings = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    settings.preview_size = settings.preview_size.clamped();
    Ok(settings)
}

/// Saves settings so that `path` always holds either the old or the new file,
/// even if the process dies part-way.
pub fn save(path: &Path, settings: &Settings) -> Result<(), SettingsError> {
    static SEQUENCE: AtomicU32 = AtomicU32::new(0);

    let mut settings = settings.clone();
    settings.preview_size = settings.preview_size.clamped();
    let json = serde_json::to_vec_pretty(&settings)?;

    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory).map_err(io_error(directory))?;
    }

    let temporary = path.with_extension(format!(
        "json.{}-{}.tmp",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));

    let written = write_synced(&temporary, &json).and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = written {
        // Best effort: the original error matters more than a leftover file.
        let _ = fs::remove_file(&temporary);
        return Err(io_error(path)(error));
    }
    Ok(())
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::File::create_new(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unique empty directory, removed when dropped.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let path = std::env::temp_dir().join(format!(
                "qp-settings-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<_> = fs::read_dir(&self.0)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_gives_defaults_without_creating_it() {
        let dir = TempDir::new();
        let (settings, source) = load(&dir.file()).unwrap();
        assert_eq!(settings, Settings::default());
        assert_eq!(source, Source::Defaults);
        assert!(dir.names().is_empty());
    }

    #[test]
    fn saved_settings_load_back_and_leave_no_temporary_file() {
        let dir = TempDir::new();
        let path = dir.0.join("nested").join("settings.json");
        let mut settings = Settings {
            theme: Theme::Dark,
            ..Settings::default()
        };
        save(&path, &settings).unwrap();
        settings.shortcut_enabled = false;
        save(&path, &settings).unwrap();

        assert_eq!(load(&path).unwrap(), (settings, Source::File));
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn missing_and_unknown_fields_are_tolerated() {
        let dir = TempDir::new();
        fs::write(dir.file(), r#"{"theme":"light","futureOption":true}"#).unwrap();
        let (settings, source) = load(&dir.file()).unwrap();
        assert_eq!(
            settings,
            Settings {
                theme: Theme::Light,
                ..Settings::default()
            }
        );
        assert_eq!(source, Source::File);
    }

    #[test]
    fn byte_order_mark_is_accepted() {
        let dir = TempDir::new();
        fs::write(dir.file(), b"\xef\xbb\xbf{\"theme\":\"dark\"}").unwrap();
        assert_eq!(load(&dir.file()).unwrap().0.theme, Theme::Dark);
    }

    #[test]
    fn corrupt_file_is_backed_up_and_reported() {
        let dir = TempDir::new();
        fs::write(dir.file(), b"{ not json").unwrap();
        let (settings, source) = load(&dir.file()).unwrap();

        assert_eq!(settings, Settings::default());
        let Source::Recovered { backup, reason } = source else {
            panic!("expected recovery, got {source:?}");
        };
        assert!(!reason.is_empty());
        assert_eq!(fs::read(backup).unwrap(), b"{ not json");
        assert_eq!(dir.names(), ["settings.json.bad"]);
    }

    #[test]
    fn oversized_file_is_rejected() {
        let dir = TempDir::new();
        fs::write(dir.file(), vec![b' '; MAX_FILE_LEN as usize + 1]).unwrap();
        assert!(matches!(
            load(&dir.file()).unwrap().1,
            Source::Recovered { .. }
        ));
    }

    #[test]
    fn unreadable_settings_are_an_error_not_defaults() {
        let dir = TempDir::new();
        // A directory where the file should be cannot be read as a file.
        fs::create_dir(dir.file()).unwrap();
        assert!(load(&dir.file()).is_err());
        assert!(dir.file().is_dir(), "must be left in place");
    }

    #[test]
    fn failed_save_reports_an_error_and_cleans_up() {
        let dir = TempDir::new();
        fs::create_dir(dir.file()).unwrap();
        assert!(save(&dir.file(), &Settings::default()).is_err());
        assert_eq!(dir.names(), ["settings.json"]);
    }

    #[test]
    fn window_size_is_clamped_on_load_and_save() {
        let dir = TempDir::new();
        fs::write(dir.file(), r#"{"previewSize":{"width":0,"height":999999}}"#).unwrap();
        let (mut settings, _) = load(&dir.file()).unwrap();
        assert_eq!(
            settings.preview_size,
            PreviewSize {
                width: 320,
                height: 4320
            }
        );

        settings.preview_size = PreviewSize {
            width: 1,
            height: 1,
        };
        save(&dir.file(), &settings).unwrap();
        assert_eq!(load(&dir.file()).unwrap().0.preview_size, PreviewSize::MIN);
    }

    #[test]
    fn file_uses_the_documented_field_names() {
        let json = serde_json::to_value(Settings::default()).unwrap();
        for key in [
            "shortcutEnabled",
            "launchAtStartup",
            "startMinimized",
            "theme",
            "previewSize",
        ] {
            assert!(json.get(key).is_some(), "{key}");
        }
        assert_eq!(json["theme"], "system");
    }
}
