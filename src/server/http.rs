//! easy-abc - Web server
//! =====================
//!
//! A small web server for the author's own computer.

use super::*;

pub struct LocalServer(Router);

impl LocalServer {
    /// Answers every address with `answer`, which receives the decoded path.
    pub fn new(answer: impl Fn(&str) -> Response + Clone + Send + Sync + 'static) -> Self {
        let home = answer.clone();
        let page = async move |UrlPath(path): UrlPath<String>| answer(&format!("/{path}"));
        Self(
            Router::new()
                .route("/", get(async move || home("/")))
                .route("/{*path}", get(page)),
        )
    }

    pub fn route(self, path: &str, handler: MethodRouter) -> Self {
        Self(self.0.route(path, handler))
    }

    /// Runs until the program is stopped.
    pub fn listen(self, address: &str) -> Result<(), ServerErr> {
        let serve = async { axum::serve(TcpListener::bind(address).await?, self.0).await };
        Runtime::new()
            .and_then(|runtime| runtime.block_on(serve))
            .map_err(|source| ServerErr::Serve {
                address: address.to_owned(),
                source,
            })
    }
}

/// Tells browsers what a file contains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaType(pub &'static str);

impl MediaType {
    pub const CSS: Self = Self("text/css; charset=utf-8");
    pub const HTML: Self = Self("text/html; charset=utf-8");
    pub const XML: Self = Self("application/xml; charset=utf-8");

    pub fn of(path: &Path) -> Self {
        let extension = path.extension().unwrap_or_default().to_ascii_lowercase();
        match extension.to_str().unwrap_or_default() {
            "html" => Self::HTML,
            "css" => Self::CSS,
            "xml" => Self::XML,
            "js" => Self("text/javascript; charset=utf-8"),
            "json" => Self("application/json"),
            "txt" | "md" => Self("text/plain; charset=utf-8"),
            "wasm" => Self("application/wasm"),
            "png" => Self("image/png"),
            "jpg" | "jpeg" => Self("image/jpeg"),
            "gif" => Self("image/gif"),
            "webp" => Self("image/webp"),
            "avif" => Self("image/avif"),
            "svg" => Self("image/svg+xml"),
            "ico" => Self("image/x-icon"),
            "ttf" => Self("font/ttf"),
            "otf" => Self("font/otf"),
            "woff" => Self("font/woff"),
            "woff2" => Self("font/woff2"),
            "mp4" => Self("video/mp4"),
            "webm" => Self("video/webm"),
            "mp3" => Self("audio/mpeg"),
            "pdf" => Self("application/pdf"),
            _ => Self("application/octet-stream"),
        }
    }

    pub fn respond(self, body: impl IntoResponse) -> Response {
        (
            [
                (header::CONTENT_TYPE, self.0),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            body,
        )
            .into_response()
    }

    pub fn respond_with_file(path: &Path) -> Response {
        match fs::read(path) {
            Ok(bytes) => Self::of(path).respond(bytes),
            Err(err) => (StatusCode::NOT_FOUND, err.to_string()).into_response(),
        }
    }
}
