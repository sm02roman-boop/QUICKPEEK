//! Builds the response for one request on the previewed file.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::num::NonZeroU64;
use std::path::Path;

use crate::preview::MAX_IMAGE_BYTES;
use crate::range::{self, Limits, Response};

const LIMITS: Limits = Limits {
    max_chunk: NonZeroU64::new(4 * 1024 * 1024).expect("not zero"),
    max_full: MAX_IMAGE_BYTES,
};

#[derive(Debug)]
pub struct Served {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

impl Served {
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }
}

/// The pages that may read previewed files with a script: the app's own.
const INTERFACE_ORIGINS: [&str; 2] = ["http://tauri.localhost", "tauri://localhost"];

/// Headers that let the interface read a response. The interface and the files
/// have different origins, so without them the webview hides the content.
/// Other origins get nothing.
pub fn cors_headers(origin: Option<&str>) -> Vec<(&'static str, String)> {
    let Some(origin) = origin.filter(|origin| INTERFACE_ORIGINS.contains(origin)) else {
        return Vec::new();
    };
    vec![
        ("Access-Control-Allow-Origin", origin.to_owned()),
        ("Access-Control-Allow-Methods", "GET".to_owned()),
        ("Access-Control-Allow-Headers", "Range".to_owned()),
        (
            "Access-Control-Expose-Headers",
            "Content-Range, Content-Length, Accept-Ranges".to_owned(),
        ),
        ("Vary", "Origin".to_owned()),
    ]
}

/// Reads `path` as the request asks. The file is opened for this call only, so
/// the preview never keeps it locked.
pub fn serve(path: &Path, mime: &str, range_header: Option<&str>) -> Served {
    match read(path, mime, range_header) {
        Ok(served) => served,
        Err(error) => Served::empty(match error.kind() {
            io::ErrorKind::NotFound => 404,
            io::ErrorKind::PermissionDenied => 403,
            _ => 500,
        }),
    }
}

fn read(path: &Path, mime: &str, range_header: Option<&str>) -> io::Result<Served> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();

    let (status, start, count, content_range) = match range::respond(range_header, length, LIMITS) {
        Response::Full => (200, 0, length, None),
        Response::Partial(part) => (
            206,
            part.start,
            part.len(),
            Some(format!("bytes {}-{}/{length}", part.start, part.end)),
        ),
        Response::TooLarge => return Ok(Served::empty(413)),
        Response::Unsatisfiable => {
            let mut served = Served::empty(416);
            served
                .headers
                .push(("Content-Range", format!("bytes */{length}")));
            return Ok(served);
        }
    };

    file.seek(SeekFrom::Start(start))?;
    let mut body = Vec::new();
    file.take(count).read_to_end(&mut body)?;
    if body.len() as u64 != count {
        // The file shrank while being read; a short body would be corrupt.
        return Ok(Served::empty(500));
    }

    let mut headers = vec![
        ("Content-Type", mime.to_owned()),
        ("Content-Length", body.len().to_string()),
        ("Accept-Ranges", "bytes".to_owned()),
        ("Cache-Control", "no-store".to_owned()),
        ("X-Content-Type-Options", "nosniff".to_owned()),
        // An SVG file must never run scripts or load anything.
        (
            "Content-Security-Policy",
            "default-src 'none'; style-src 'unsafe-inline'".to_owned(),
        ),
    ];
    if let Some(value) = content_range {
        headers.push(("Content-Range", value));
    }
    Ok(Served {
        status,
        headers,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempDir;

    fn header<'a>(served: &'a Served, name: &str) -> Option<&'a str> {
        served
            .headers
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn whole_file_is_served_with_its_type_and_safety_headers() {
        let dir = TempDir::new();
        let path = dir.0.join("a.svg");
        std::fs::write(&path, b"<svg/>").unwrap();
        let served = serve(&path, "image/svg+xml", None);
        assert_eq!(served.status, 200);
        assert_eq!(served.body, b"<svg/>");
        assert_eq!(header(&served, "Content-Type"), Some("image/svg+xml"));
        assert_eq!(header(&served, "Content-Length"), Some("6"));
        assert!(
            header(&served, "Content-Security-Policy")
                .unwrap()
                .starts_with("default-src 'none'")
        );
    }

    #[test]
    fn range_is_served_partially() {
        let dir = TempDir::new();
        let path = dir.0.join("a.bin");
        std::fs::write(&path, b"0123456789").unwrap();
        let served = serve(&path, "application/octet-stream", Some("bytes=2-4"));
        assert_eq!(served.status, 206);
        assert_eq!(served.body, b"234");
        assert_eq!(header(&served, "Content-Range"), Some("bytes 2-4/10"));
    }

    #[test]
    fn only_the_interface_may_read_responses_from_a_script() {
        let allowed = cors_headers(Some("http://tauri.localhost"));
        assert!(allowed.contains(&(
            "Access-Control-Allow-Origin",
            "http://tauri.localhost".to_owned()
        )));
        assert!(cors_headers(Some("https://example.com")).is_empty());
        assert!(cors_headers(Some("null")).is_empty());
        assert!(cors_headers(None).is_empty());
    }

    #[test]
    fn bad_range_and_missing_file_report_their_status() {
        let dir = TempDir::new();
        let path = dir.0.join("a.bin");
        std::fs::write(&path, b"01").unwrap();
        assert_eq!(serve(&path, "x", Some("bytes=9-")).status, 416);
        assert_eq!(serve(&dir.0.join("none"), "x", None).status, 404);
    }
}
