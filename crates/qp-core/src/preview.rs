//! Describes a selected item: what the preview window should show for it.

use std::fs::{self, Metadata};
use std::io::{self, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::classify::{self, FileKind, ImageFormat, Support};

/// Images above this size are not loaded; the webview would need several times
/// as much memory to decode them.
pub const MAX_IMAGE_BYTES: u64 = 200 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// Rendered as a picture.
    Image,
    /// The information card for a file.
    File,
    /// The information card for a folder.
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Description {
    pub name: String,
    /// Upper-case, without the dot. Empty when there is none.
    pub extension: String,
    pub view: View,
    /// Content type to serve the file with, when `view` shows its content.
    pub mime: Option<&'static str>,
    pub size_bytes: Option<u64>,
    /// Milliseconds since 1970.
    pub modified_ms: Option<u64>,
    pub created_ms: Option<u64>,
    /// The containing folder.
    pub location: String,
    /// Why there is no preview, in words for the user.
    pub note: Option<String>,
    /// Whether "open with the default app" is offered.
    pub can_open: bool,
}

/// Describes the item at `path`. It always returns something to show: problems
/// become the note on the information card.
pub fn describe(path: &Path) -> Description {
    let name = path
        .file_name()
        .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
        .into_owned();
    let mut description = Description {
        extension: path
            .extension()
            .map(|extension| extension.to_string_lossy().to_uppercase())
            .unwrap_or_default(),
        view: View::File,
        mime: None,
        size_bytes: None,
        modified_ms: None,
        created_ms: None,
        location: path
            .parent()
            .map(|parent| parent.to_string_lossy().into_owned())
            .unwrap_or_default(),
        note: None,
        // Opening a program would run it, which a preview must never invite.
        can_open: !classify::is_executable(&name),
        name,
    };

    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            description.note = Some(explain(&error));
            description.can_open = false;
            return description;
        }
    };
    description.modified_ms = metadata.modified().ok().and_then(milliseconds);
    description.created_ms = metadata.created().ok().and_then(milliseconds);

    if metadata.is_dir() {
        description.view = View::Folder;
        description.extension.clear();
        description.can_open = true;
        return description;
    }
    description.size_bytes = Some(metadata.len());

    if is_online_only(&metadata) {
        description.note = Some(
            "This file is stored online only. Open it to download it; \
             QuickPeek does not start downloads by itself."
                .into(),
        );
        return description;
    }

    let head = match read_head(path) {
        Ok(head) => head,
        Err(error) => {
            description.note = Some(explain(&error));
            return description;
        }
    };
    let kind = classify::classify(&description.name, &head);
    match kind {
        FileKind::Image(ImageFormat::Tiff) => {
            description.note = Some("TIFF previews are not available yet.".into());
        }
        FileKind::Image(_) if kind.support() == Support::Native => {
            if metadata.len() > MAX_IMAGE_BYTES {
                description.note = Some("This image is too large to preview.".into());
            } else {
                description.view = View::Image;
                description.mime = Some(kind.mime());
            }
        }
        FileKind::Video(_) => {
            description.note = Some("Video previews are not available yet.".into());
        }
        FileKind::Audio(_) => {
            description.note = Some("Audio previews are not available yet.".into());
        }
        FileKind::Pdf => {
            description.note = Some("PDF previews are not available yet.".into());
        }
        FileKind::Text(_) => {
            description.note = Some("Text previews are not available yet.".into());
        }
        FileKind::Image(_) | FileKind::Unsupported => {}
    }
    description
}

fn read_head(path: &Path) -> io::Result<Vec<u8>> {
    let mut head = Vec::with_capacity(classify::SNIFF_LEN);
    fs::File::open(path)?
        .take(classify::SNIFF_LEN as u64)
        .read_to_end(&mut head)?;
    Ok(head)
}

fn explain(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::NotFound => "This file no longer exists.".into(),
        io::ErrorKind::PermissionDenied => "You do not have permission to read this file.".into(),
        _ => format!("This file cannot be read: {error}"),
    }
}

fn milliseconds(time: SystemTime) -> Option<u64> {
    let elapsed = time.duration_since(UNIX_EPOCH).ok()?;
    u64::try_from(elapsed.as_millis()).ok()
}

/// A cloud placeholder (for example OneDrive "online only"): reading it would
/// download it.
#[cfg(windows)]
fn is_online_only(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const OFFLINE: u32 = 0x0000_1000;
    const RECALL_ON_OPEN: u32 = 0x0004_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
    metadata.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

#[cfg(not(windows))]
fn is_online_only(_metadata: &Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    #[test]
    fn image_is_shown_as_a_picture() {
        let dir = TempDir::new();
        let path = dir.0.join("ছবি 📷.png");
        fs::write(&path, PNG).unwrap();
        let description = describe(&path);
        assert_eq!(description.view, View::Image);
        assert_eq!(description.mime, Some("image/png"));
        assert_eq!(description.name, "ছবি 📷.png");
        assert_eq!(description.extension, "PNG");
        assert_eq!(description.size_bytes, Some(PNG.len() as u64));
        assert!(description.modified_ms.is_some());
        assert!(description.note.is_none());
    }

    #[test]
    fn folder_gets_the_folder_card() {
        let dir = TempDir::new();
        let path = dir.0.join("Dr. Example v2.0");
        fs::create_dir(&path).unwrap();
        let description = describe(&path);
        assert_eq!(description.view, View::Folder);
        assert_eq!(description.extension, "");
        assert!(description.can_open);
        assert_eq!(description.size_bytes, None);
    }

    #[test]
    fn missing_file_is_explained() {
        let dir = TempDir::new();
        let description = describe(&dir.0.join("gone.png"));
        assert_eq!(description.view, View::File);
        assert_eq!(
            description.note.as_deref(),
            Some("This file no longer exists.")
        );
        assert!(!description.can_open);
    }

    #[test]
    fn unfinished_formats_say_so_and_are_never_served() {
        let dir = TempDir::new();
        for (name, word) in [
            ("a.pdf", "PDF"),
            ("a.mp4", "Video"),
            ("a.mp3", "Audio"),
            ("a.txt", "Text"),
            ("a.tif", "TIFF"),
        ] {
            let path = dir.0.join(name);
            fs::write(&path, b"x").unwrap();
            let description = describe(&path);
            assert_eq!(description.view, View::File, "{name}");
            assert_eq!(description.mime, None, "{name}");
            assert!(description.note.unwrap().starts_with(word), "{name}");
        }
    }

    #[test]
    fn programs_cannot_be_opened_from_the_preview() {
        let dir = TempDir::new();
        let path = dir.0.join("setup.exe");
        fs::write(&path, b"MZ\0\0").unwrap();
        assert!(!describe(&path).can_open);
    }

    #[test]
    fn oversized_image_is_not_served() {
        let dir = TempDir::new();
        let path = dir.0.join("huge.png");
        let file = fs::File::create(&path).unwrap();
        // A sparse file: the length is large but nothing is written.
        file.set_len(MAX_IMAGE_BYTES + 1).unwrap();
        let description = describe(&path);
        assert_eq!(description.view, View::File);
        assert!(description.note.unwrap().contains("too large"));
    }
}
