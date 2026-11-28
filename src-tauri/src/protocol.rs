//! The `qp` protocol: the only way the interface can read a file. A request
//! names a token, never a path.

use qp_core::serve::{self, Served};
use tauri::http::{Method, Request, Response};

use crate::shared::Shared;

pub fn respond(shared: &Shared, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
    };
    let mut served = if request.method() == Method::OPTIONS {
        // The webview asks first whether a script may send a `Range` header.
        Served::empty(204)
    } else if request.method() == Method::GET {
        let token = request.uri().path().trim_start_matches('/');
        match shared.served(token) {
            Some(file) => serve::serve(&file.path, file.mime, header("range")),
            None => Served::empty(404),
        }
    } else {
        Served::empty(405)
    };

    if served.status >= 400 {
        log::warn!(
            "preview content request failed with status {}",
            served.status
        );
    }
    served.headers.extend(serve::cors_headers(header("origin")));
    let mut response = Response::builder().status(served.status);
    for (name, value) in served.headers {
        response = response.header(name, value);
    }
    response.body(served.body).unwrap_or_else(|error| {
        log::error!("cannot build a response: {error}");
        let mut failure = Response::new(Vec::new());
        *failure.status_mut() = tauri::http::StatusCode::INTERNAL_SERVER_ERROR;
        failure
    })
}
