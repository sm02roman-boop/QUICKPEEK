//! Decides what a file is and how it can be previewed.
//!
//! The extension gives a first answer. The first bytes of the file correct it
//! when they clearly say otherwise (for example a PNG saved as `photo.jpg`).
//! Readable text is never reinterpreted: a document that merely mentions a
//! signature must not turn into a video.
//! A damaged file keeps the kind its extension promises, so that the matching
//! renderer can report the failure and fall back to the information card.

/// How many bytes from the start of a file [`classify`] can make use of.
pub const SNIFF_LEN: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Gif,
    Bmp,
    Tiff,
    Svg,
    Ico,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFormat {
    Mp4,
    Mkv,
    Mov,
    Avi,
    Webm,
    Wmv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioFormat {
    Mp3,
    Wav,
    Flac,
    Aac,
    Ogg,
    M4a,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TextFormat {
    Plain,
    Markdown,
    Json,
    Xml,
    Csv,
    Log,
    /// Source code or configuration, shown with syntax highlighting.
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Image(ImageFormat),
    Video(VideoFormat),
    Audio(AudioFormat),
    Pdf,
    Text(TextFormat),
    Unsupported,
}

/// What version 1 can do with a file of a given kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// The webview renders it directly. Video still depends on the codec.
    Native,
    /// The Rust side must convert it first.
    NeedsConversion,
    /// Recognised, but there is no playback backend for it yet.
    NotPlayable,
    /// Only the information card.
    InfoOnly,
}

impl FileKind {
    pub fn support(self) -> Support {
        match self {
            Self::Image(ImageFormat::Tiff) => Support::NeedsConversion,
            Self::Video(VideoFormat::Avi | VideoFormat::Wmv) => Support::NotPlayable,
            Self::Image(_) | Self::Video(_) | Self::Audio(_) | Self::Pdf | Self::Text(_) => {
                Support::Native
            }
            Self::Unsupported => Support::InfoOnly,
        }
    }

    /// Content type used when the file is served to the webview.
    pub fn mime(self) -> &'static str {
        match self {
            Self::Image(format) => match format {
                ImageFormat::Jpeg => "image/jpeg",
                ImageFormat::Png => "image/png",
                ImageFormat::Webp => "image/webp",
                ImageFormat::Gif => "image/gif",
                ImageFormat::Bmp => "image/bmp",
                ImageFormat::Tiff => "image/tiff",
                ImageFormat::Svg => "image/svg+xml",
                ImageFormat::Ico => "image/x-icon",
            },
            Self::Video(format) => match format {
                VideoFormat::Mp4 => "video/mp4",
                VideoFormat::Mkv => "video/x-matroska",
                VideoFormat::Mov => "video/quicktime",
                VideoFormat::Avi => "video/x-msvideo",
                VideoFormat::Webm => "video/webm",
                VideoFormat::Wmv => "video/x-ms-wmv",
            },
            Self::Audio(format) => match format {
                AudioFormat::Mp3 => "audio/mpeg",
                AudioFormat::Wav => "audio/wav",
                AudioFormat::Flac => "audio/flac",
                AudioFormat::Aac => "audio/aac",
                AudioFormat::Ogg => "audio/ogg",
                AudioFormat::M4a => "audio/mp4",
            },
            Self::Pdf => "application/pdf",
            // Text is always served as plain text so the webview never
            // interprets file content as a page or a script.
            Self::Text(_) => "text/plain; charset=utf-8",
            Self::Unsupported => "application/octet-stream",
        }
    }
}

/// Classifies a file from its name and up to [`SNIFF_LEN`] leading bytes.
///
/// `file_name` is the name only or a full path; only the extension is used.
/// Pass an empty `head` when the content must not be read (for example a cloud
/// placeholder file).
pub fn classify(file_name: &str, head: &[u8]) -> FileKind {
    let extension = extension(file_name);
    let by_name = extension.as_deref().and_then(from_extension);

    if let Some(kind @ FileKind::Text(_)) = by_name {
        return if head.is_empty() || looks_like_text(head) {
            kind
        } else {
            // A "text" file full of binary data is not worth showing as text.
            sniff(head, by_name).unwrap_or(FileKind::Unsupported)
        };
    }

    if let Some(by_content) = sniff(head, by_name) {
        return by_content;
    }

    match by_name {
        Some(kind) => kind,
        // README, LICENSE, Dockerfile and similar have no extension.
        None if extension.is_none() && !head.is_empty() && looks_like_text(head) => {
            FileKind::Text(TextFormat::Plain)
        }
        None => FileKind::Unsupported,
    }
}

/// Whether opening the file with its default application can run code.
///
/// Previewing such files as text is safe; *opening* them needs confirmation.
/// A deny-list cannot be complete, because programs can register new types; the
/// Windows layer should also ask the shell (`AssocIsDangerous`).
pub fn is_executable(file_name: &str) -> bool {
    const EXECUTABLE: &[&str] = &[
        "application",
        "appref-ms",
        "appx",
        "appxbundle",
        "bat",
        "chm",
        "cmd",
        "com",
        "cpl",
        "diagcab",
        "exe",
        "gadget",
        "hta",
        "inf",
        "jar",
        "js",
        "jse",
        "library-ms",
        "lnk",
        "msc",
        "msi",
        "msix",
        "msixbundle",
        "msp",
        "msu",
        "pif",
        "pl",
        "ps1",
        "psc1",
        "py",
        "pyw",
        "pyz",
        "pyzw",
        "rb",
        "reg",
        "scf",
        "scr",
        "searchconnector-ms",
        "settingcontent-ms",
        "sh",
        "theme",
        "themepack",
        "url",
        "vb",
        "vbe",
        "vbs",
        "website",
        "ws",
        "wsf",
        "wsh",
    ];
    extension(file_name).is_some_and(|ext| EXECUTABLE.contains(&ext.as_str()))
}

/// Lower-cased extension, following how Windows treats names.
fn extension(file_name: &str) -> Option<String> {
    let name = file_name
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(file_name)
        // Windows ignores trailing dots and spaces: "setup.exe. " is an exe.
        .trim_end_matches(['.', ' ']);
    let (_, extension) = name.rsplit_once('.')?;
    Some(extension.to_lowercase())
}

fn from_extension(extension: &str) -> Option<FileKind> {
    use FileKind::{Audio, Image, Pdf, Text, Video};

    Some(match extension {
        "jpg" | "jpeg" | "jfif" => Image(ImageFormat::Jpeg),
        "png" => Image(ImageFormat::Png),
        "webp" => Image(ImageFormat::Webp),
        "gif" => Image(ImageFormat::Gif),
        "bmp" | "dib" => Image(ImageFormat::Bmp),
        "tif" | "tiff" => Image(ImageFormat::Tiff),
        "svg" => Image(ImageFormat::Svg),
        "ico" => Image(ImageFormat::Ico),

        "mp4" | "m4v" => Video(VideoFormat::Mp4),
        "mkv" => Video(VideoFormat::Mkv),
        "mov" => Video(VideoFormat::Mov),
        "avi" => Video(VideoFormat::Avi),
        "webm" => Video(VideoFormat::Webm),
        "wmv" => Video(VideoFormat::Wmv),

        "mp3" => Audio(AudioFormat::Mp3),
        "wav" => Audio(AudioFormat::Wav),
        "flac" => Audio(AudioFormat::Flac),
        "aac" => Audio(AudioFormat::Aac),
        "ogg" | "oga" | "opus" => Audio(AudioFormat::Ogg),
        "m4a" => Audio(AudioFormat::M4a),

        "pdf" => Pdf,

        "txt" => Text(TextFormat::Plain),
        "md" | "markdown" => Text(TextFormat::Markdown),
        "json" => Text(TextFormat::Json),
        "xml" => Text(TextFormat::Xml),
        "csv" => Text(TextFormat::Csv),
        "log" => Text(TextFormat::Log),
        "bat" | "c" | "cc" | "cfg" | "cmd" | "conf" | "cpp" | "cs" | "css" | "go" | "h" | "hpp"
        | "htm" | "html" | "ini" | "java" | "js" | "jsonc" | "jsx" | "kt" | "lua" | "php"
        | "ps1" | "py" | "rb" | "rs" | "scss" | "sh" | "sql" | "swift" | "toml" | "ts" | "tsx"
        | "vue" | "yaml" | "yml" => Text(TextFormat::Code),

        _ => return None,
    })
}

/// Identifies a format from its signature. Returns `None` when unsure.
///
/// Container formats are shared between audio and video, so the extension
/// (`by_name`) settles those cases.
fn sniff(head: &[u8], by_name: Option<FileKind>) -> Option<FileKind> {
    use FileKind::{Audio, Image, Pdf, Video};

    let starts = |signature: &[u8]| head.starts_with(signature);
    let at = |offset: usize, signature: &[u8]| {
        head.get(offset..offset + signature.len()) == Some(signature)
    };

    if starts(b"\x89PNG\r\n\x1a\n") {
        return Some(Image(ImageFormat::Png));
    }
    if starts(b"\xff\xd8\xff") {
        return Some(Image(ImageFormat::Jpeg));
    }
    if starts(b"GIF87a") || starts(b"GIF89a") {
        return Some(Image(ImageFormat::Gif));
    }
    if starts(b"II*\0") || starts(b"MM\0*") {
        // Camera raw formats are TIFF-based and must not be treated as TIFF.
        return match by_name {
            Some(Image(ImageFormat::Tiff)) => by_name,
            _ => None,
        };
    }
    if starts(b"RIFF") {
        if at(8, b"WEBP") {
            return Some(Image(ImageFormat::Webp));
        }
        if at(8, b"WAVE") {
            return Some(Audio(AudioFormat::Wav));
        }
        if at(8, b"AVI ") {
            return Some(Video(VideoFormat::Avi));
        }
        return None;
    }
    // BMP and ICO signatures are too short to trust over the extension.
    if starts(b"%PDF-") {
        return Some(Pdf);
    }
    if starts(b"fLaC") {
        return Some(Audio(AudioFormat::Flac));
    }
    if starts(b"OggS") {
        // Ogg can also carry video, which v1 does not list as supported.
        return match by_name {
            Some(Video(_)) => by_name,
            _ => Some(Audio(AudioFormat::Ogg)),
        };
    }
    // The leading size of a real `ftyp` box starts with zero bytes.
    if starts(b"\0\0") && at(4, b"ftyp") {
        return sniff_iso_media(head.get(8..12)?, by_name);
    }
    if starts(b"\x1a\x45\xdf\xa3") {
        let header = &head[..head.len().min(64)];
        let contains = |needle: &[u8]| header.windows(needle.len()).any(|w| w == needle);
        if contains(b"webm") {
            return Some(Video(VideoFormat::Webm));
        }
        if contains(b"matroska") {
            return Some(Video(VideoFormat::Mkv));
        }
        return None;
    }
    if starts(b"\x30\x26\xb2\x75\x8e\x66\xcf\x11") {
        // ASF also holds WMA audio, which is not a supported format.
        return match by_name {
            Some(Video(VideoFormat::Wmv)) => by_name,
            _ => Some(FileKind::Unsupported),
        };
    }
    None
}

/// MP4, MOV, M4A and HEIC share one container; the brand tells them apart.
fn sniff_iso_media(brand: &[u8], by_name: Option<FileKind>) -> Option<FileKind> {
    use FileKind::{Audio, Video};

    match brand {
        b"M4A " | b"M4B " => Some(Audio(AudioFormat::M4a)),
        // Still-image brands (HEIC, AVIF) are not supported formats.
        b"heic" | b"heix" | b"mif1" | b"avif" => Some(FileKind::Unsupported),
        _ => match by_name {
            // Generic brands are used for audio-only files too.
            Some(Audio(AudioFormat::M4a) | Video(VideoFormat::Mp4 | VideoFormat::Mov)) => by_name,
            _ if brand == b"qt  " => Some(Video(VideoFormat::Mov)),
            _ => Some(Video(VideoFormat::Mp4)),
        },
    }
}

/// A cheap check that the bytes are text: a Unicode BOM, or no NUL and few
/// control characters. Legacy single-byte encodings pass.
fn looks_like_text(head: &[u8]) -> bool {
    if head.starts_with(b"\xff\xfe") || head.starts_with(b"\xfe\xff") {
        return true;
    }
    let mut controls = 0usize;
    for &byte in head {
        match byte {
            0 => return false,
            // Tab, line feed, form feed, carriage return and ANSI escape.
            b'\t' | b'\n' | 0x0c | b'\r' | 0x1b => {}
            0x01..=0x1f => controls += 1,
            _ => {}
        }
    }
    controls * 20 <= head.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    fn iso(brand: &[u8; 4]) -> Vec<u8> {
        [b"\0\0\0\x18ftyp".as_slice(), brand, b"\0\0\0\0"].concat()
    }

    #[test]
    fn every_format_in_the_brief_is_recognised_by_extension() {
        let names = [
            "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "svg", "ico", "mp4", "mkv", "mov",
            "avi", "webm", "wmv", "mp3", "wav", "flac", "aac", "ogg", "m4a", "pdf", "txt", "md",
            "json", "xml", "csv", "log",
        ];
        for extension in names {
            assert_ne!(
                classify(&format!("file.{extension}"), b""),
                FileKind::Unsupported,
                "{extension}"
            );
        }
    }

    #[test]
    fn extension_matching_ignores_case_and_handles_windows_paths() {
        assert_eq!(
            classify(r"C:\Users\A B\ছবি 📷.JPG", b""),
            FileKind::Image(ImageFormat::Jpeg)
        );
        assert_eq!(classify(r"C:\v1.2\notes", b""), FileKind::Unsupported);
    }

    #[test]
    fn content_overrides_a_wrong_extension() {
        assert_eq!(
            classify("photo.jpg", PNG),
            FileKind::Image(ImageFormat::Png)
        );
        assert_eq!(classify("report.jpg", b"%PDF-1.7\n"), FileKind::Pdf);
        assert_eq!(classify("report.txt", b"%PDF-1.7\n\0\x01"), FileKind::Pdf);
        assert_eq!(
            classify("noextension", PNG),
            FileKind::Image(ImageFormat::Png)
        );
    }

    #[test]
    fn text_that_happens_to_contain_a_signature_stays_text() {
        // Bytes 4..8 are "ftyp", the marker of an MP4 file.
        let batch = b"The ftype command links a file type to a program.";
        assert_eq!(
            classify("help.txt", batch),
            FileKind::Text(TextFormat::Plain)
        );
        assert_eq!(classify("README", batch), FileKind::Text(TextFormat::Plain));
        for head in [
            b"OggS is a container".as_slice(),
            b"fLaC notes",
            b"%PDF- explained",
            b"GIF89a spec",
        ] {
            assert_eq!(
                classify("notes.md", head),
                FileKind::Text(TextFormat::Markdown)
            );
        }
    }

    #[test]
    fn damaged_media_keeps_the_kind_its_extension_promises() {
        assert_eq!(
            classify("broken.png", b"not a png at all"),
            FileKind::Image(ImageFormat::Png)
        );
        assert_eq!(classify("empty.pdf", b""), FileKind::Pdf);
    }

    #[test]
    fn riff_containers_are_told_apart() {
        let riff = |kind: &[u8]| [b"RIFF\0\0\0\0".as_slice(), kind].concat();
        assert_eq!(
            classify("a", &riff(b"WEBP")),
            FileKind::Image(ImageFormat::Webp)
        );
        assert_eq!(
            classify("a", &riff(b"WAVE")),
            FileKind::Audio(AudioFormat::Wav)
        );
        assert_eq!(
            classify("a", &riff(b"AVI ")),
            FileKind::Video(VideoFormat::Avi)
        );
    }

    #[test]
    fn shared_iso_container_respects_brand_then_extension() {
        assert_eq!(
            classify("song.mp4", &iso(b"M4A ")),
            FileKind::Audio(AudioFormat::M4a)
        );
        assert_eq!(
            classify("song.m4a", &iso(b"isom")),
            FileKind::Audio(AudioFormat::M4a)
        );
        assert_eq!(
            classify("clip.mov", &iso(b"isom")),
            FileKind::Video(VideoFormat::Mov)
        );
        assert_eq!(
            classify("clip", &iso(b"qt  ")),
            FileKind::Video(VideoFormat::Mov)
        );
        assert_eq!(classify("photo.heic", &iso(b"heic")), FileKind::Unsupported);
    }

    #[test]
    fn matroska_and_webm_are_told_apart() {
        let ebml = |doc: &[u8]| [b"\x1a\x45\xdf\xa3\x9f\x42\x82\x84".as_slice(), doc].concat();
        assert_eq!(
            classify("a.mkv", &ebml(b"webm")),
            FileKind::Video(VideoFormat::Webm)
        );
        assert_eq!(
            classify("a.webm", &ebml(b"matroska")),
            FileKind::Video(VideoFormat::Mkv)
        );
    }

    #[test]
    fn tiff_based_raw_photos_are_not_treated_as_tiff() {
        assert_eq!(
            classify("shot.nef", b"II*\0\x08\0\0\0"),
            FileKind::Unsupported
        );
        assert_eq!(
            classify("scan.tif", b"II*\0\x08\0\0\0"),
            FileKind::Image(ImageFormat::Tiff)
        );
    }

    #[test]
    fn binary_data_with_a_text_extension_is_not_rendered_as_text() {
        assert_eq!(classify("data.txt", b"abc\0\0\0def"), FileKind::Unsupported);
    }

    #[test]
    fn utf16_text_with_bom_is_text() {
        assert_eq!(
            classify("windows.log", b"\xff\xfeh\0i\0"),
            FileKind::Text(TextFormat::Log)
        );
    }

    #[test]
    fn extensionless_text_is_previewed_but_unknown_extensions_are_not() {
        assert_eq!(
            classify("LICENSE", b"Permission is hereby granted"),
            FileKind::Text(TextFormat::Plain)
        );
        assert_eq!(classify("thing.xyz", b"hello"), FileKind::Unsupported);
        assert_eq!(classify("blob", b"\0\x01\x02"), FileKind::Unsupported);
    }

    #[test]
    fn short_or_truncated_headers_never_panic() {
        let samples: [&[u8]; 6] = [
            PNG,
            b"RIFF",
            b"\0\0\0\x18ftypiso",
            b"\x1a\x45\xdf\xa3",
            b"BM",
            b"",
        ];
        for sample in samples {
            for length in 0..=sample.len() {
                classify("x.bin", &sample[..length]);
                classify("x", &sample[..length]);
            }
        }
    }

    #[test]
    fn support_reflects_version_one_limits() {
        assert_eq!(classify("a.avi", b"").support(), Support::NotPlayable);
        assert_eq!(classify("a.wmv", b"").support(), Support::NotPlayable);
        assert_eq!(classify("a.tif", b"").support(), Support::NeedsConversion);
        assert_eq!(classify("a.mp4", b"").support(), Support::Native);
        assert_eq!(classify("a.zip", b"").support(), Support::InfoOnly);
    }

    #[test]
    fn html_is_served_as_plain_text() {
        assert_eq!(
            classify("page.html", b"").mime(),
            "text/plain; charset=utf-8"
        );
    }

    #[test]
    fn executables_are_flagged_including_windows_name_tricks() {
        for name in [
            "a.exe",
            "A.EXE",
            "run.bat",
            "x.ps1",
            "setup.exe. ",
            "photo.jpg.scr",
            "l.lnk",
        ] {
            assert!(is_executable(name), "{name}");
        }
        for name in ["a.txt", "a.png", "exe", "a.exe.txt"] {
            assert!(!is_executable(name), "{name}");
        }
    }
}
