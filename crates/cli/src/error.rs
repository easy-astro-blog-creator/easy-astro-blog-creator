//! easy-abc-cli - Errors
//! =====================
//!
//! Every message says what the author can do.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum CliErr {
    #[error(transparent)]
    Root(#[from] SiteRootErr),
    #[error("{0}\n\nCorrect these files, then try again.")]
    Content(#[from] Problems),
    #[error("cannot access {}: {source}", .path.display())]
    File { path: PathBuf, source: io::Error },
    #[error(
        "`dx`, the Dioxus command line tool, is missing. Install it with\n\n    cargo install cargo-binstall\n    cargo binstall dioxus-cli@{}\n",
        Dx::VERSION
    )]
    DxMissing,
    #[error(
        "`dx` stopped with an error, see the messages above. The blog needs its version {}, \
         `dx --version` tells which one you have.",
        Dx::VERSION
    )]
    Dx,
    #[error("the blog's program stopped with an error, see the messages above")]
    Program,
    #[error(
        "Tailwind CSS could not make the stylesheet, check your last changes to `tailwind.css` \
         and `src/styles`"
    )]
    NoStylesheet,
    #[error("`{0}` has no letter or number that can be used in the post's address")]
    NoSlug(String),
}

impl CliErr {
    /// For `map_err`: names the file or folder that caused the problem.
    pub fn file(path: impl Into<PathBuf>) -> impl FnOnce(io::Error) -> Self {
        let path = path.into();
        move |source| Self::File { path, source }
    }
}
