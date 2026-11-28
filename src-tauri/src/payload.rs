//! The message that tells the interface what to display.

use qp_core::controller::{Content, Preview};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Payload {
    pub token: String,
    pub content: Content,
    /// Where to load the file's content, when it is shown.
    pub url: Option<String>,
}

impl Payload {
    pub fn new(preview: &Preview) -> Self {
        Self {
            token: preview.token.clone(),
            content: preview.content.clone(),
            url: preview.file.is_some().then(|| url(&preview.token)),
        }
    }
}

/// WebView2 reaches custom protocols through a `.localhost` host.
fn url(token: &str) -> String {
    if cfg!(windows) {
        format!("http://qp.localhost/{token}")
    } else {
        format!("qp://localhost/{token}")
    }
}
