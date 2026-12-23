//! easy-abc-content - The blog's folder
//! ====================================
//!
//! Where everything is.

use super::*;

#[derive(Debug, thiserror::Error)]
#[error("no blog found in {} or any folder above it (looked for {})", .0.display(), SiteRoot::CONFIG_FILE)]
pub struct SiteRootErr(PathBuf);

/// The folder that holds the blog: its settings, posts, images and static files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteRoot(PathBuf);

impl SiteRoot {
    pub const CONFIG_FILE: &str = "public/easyAbcUserConfig.toml";
    pub const PUBLIC_DIR: &str = "public";
    pub const BLOG_DIR: &str = "public/personal-blog/blog";
    pub const EASY_DIR: &str = "src/content/easy";
    pub const READ_ME: &str = "README.md";

    /// Returns the nearest folder, starting at `start` and going up, that contains the settings file.
    pub fn find(start: &Path) -> Result<Self, SiteRootErr> {
        // A relative path such as `.` does not say which folders are above it.
        let start = path::absolute(start).unwrap_or_else(|_| start.to_path_buf());
        let root = start
            .ancestors()
            .find(|folder| folder.join(Self::CONFIG_FILE).is_file())
            .map(|folder| Self(folder.to_path_buf()));
        root.ok_or(SiteRootErr(start))
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }

    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.0.join(Self::CONFIG_FILE)
    }

    #[must_use]
    pub fn public_dir(&self) -> PathBuf {
        self.0.join(Self::PUBLIC_DIR)
    }

    #[must_use]
    pub fn blog_dir(&self) -> PathBuf {
        self.0.join(Self::BLOG_DIR)
    }

    #[must_use]
    pub fn easy_dir(&self) -> PathBuf {
        self.0.join(Self::EASY_DIR)
    }

    #[must_use]
    pub fn read_me(&self) -> PathBuf {
        self.0.join(Self::READ_ME)
    }

    /// Shortens a path inside the blog for messages, always with forward slashes.
    #[must_use]
    pub fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.0)
            .unwrap_or(path)
            .components()
            .collect::<PathBuf>()
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// Reads one of the blog's text files. What Windows editors may add to them is left out.
    pub fn read_text(&self, path: &Path) -> Result<String, Problem> {
        let text = fs::read_to_string(path)
            .map_err(|err| Problem::new(self.relative(path), format!("cannot be read: {err}")))?;
        Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
    }
}
