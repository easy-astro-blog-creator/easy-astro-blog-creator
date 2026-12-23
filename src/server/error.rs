//! easy-abc - Errors
//! =================
//!
//! What can go wrong while the site is made or shown.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum ServerErr {
    #[error(transparent)]
    Root(#[from] SiteRootErr),
    #[error(transparent)]
    Content(#[from] Problems),
    #[error(transparent)]
    Image(#[from] ImageErr),
    #[error("cannot access {}: {source}", .path.display())]
    File { path: PathBuf, source: io::Error },
    #[error("cannot serve the blog at http://{address}/: {source}")]
    Serve { address: String, source: io::Error },
}

impl ServerErr {
    /// For `map_err`: names the file or folder that caused the problem.
    pub fn file(path: impl Into<PathBuf>) -> impl FnOnce(io::Error) -> Self {
        let path = path.into();
        move |source| Self::File { path, source }
    }
}
