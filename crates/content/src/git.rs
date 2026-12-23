//! easy-abc-content - Git dates
//! ============================
//!
//! The day on which each post was last changed.

use super::*;

/// The day of the last commit of each post, by its path relative to the blog's folder.
///
/// Empty when git is missing or the blog is not in a repository, and also when the repository is
/// shallow: such a copy pretends that its oldest commit wrote every file.
#[derive(Debug, Clone, Default)]
pub struct GitDates(HashMap<String, PostDate>);

impl GitDates {
    pub fn read(root: &SiteRoot) -> Self {
        let is_complete = Self::git(root, &["rev-parse", "--is-shallow-repository"])
            .is_some_and(|answer| answer.trim() == "false");
        if !is_complete {
            return Self::default();
        }
        // The options keep the output the same whatever the user has configured.
        let log = Self::git(
            root,
            &[
                "-c",
                "log.showRoot=true",
                "log",
                "--format=%x01%cs",
                "--name-only",
                "-z",
                "-c",
                "--relative",
                "--no-renames",
                "--no-color",
                "--no-show-signature",
                "--",
                SiteRoot::BLOG_DIR,
                SiteRoot::EASY_DIR,
            ],
        );
        Self::parse(&log.unwrap_or_default())
    }

    #[must_use]
    pub fn last_change(&self, file: &str) -> Option<PostDate> {
        self.0.get(file).copied()
    }

    /// Reads one `\x01date\0\nfile\0file\0` after the other, newest first.
    fn parse(log: &str) -> Self {
        let mut dates = HashMap::new();
        for commit in log.split('\u{1}') {
            let Some((date, files)) = commit.split_once('\0') else {
                continue;
            };
            let Ok(date) = date.parse() else { continue };
            for file in files.split('\0').map(|file| file.trim_start_matches('\n')) {
                dates.entry(file.to_owned()).or_insert(date);
            }
        }
        Self(dates)
    }

    fn git(root: &SiteRoot, arguments: &[&str]) -> Option<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root.path())
            .args(arguments)
            .output()
            .ok()
            .filter(|output| output.status.success())?;
        Some(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
