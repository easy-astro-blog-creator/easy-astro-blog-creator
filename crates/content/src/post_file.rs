//! easy-abc-content - Post files
//! =============================
//!
//! Which files are posts, and the address that each of them gets.

use super::*;

/// A Markdown file somewhere below the folder of a collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostFile {
    pub path: PathBuf,
    /// A post keeps its address while it is hidden. `None` if the file's name cannot be one.
    pub slug: Option<Slug>,
    /// Whether the name of the file, or of a folder that it is in, starts with `_`.
    pub is_hidden: bool,
}

impl PostFile {
    /// The folder where the post looks for its images.
    #[must_use]
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }

    /// Every post below `folder`, also hidden ones, in a fixed order. A blog without the folder is
    /// fine.
    pub fn find_all(folder: &Path) -> io::Result<Vec<Self>> {
        let mut files = Vec::new();
        let mut folders = vec![(folder.to_path_buf(), false)];
        while let Some((parent, is_hidden)) = folders.pop() {
            for path in Self::entries(&parent)? {
                let is_hidden = is_hidden || Self::has_mark(&path);
                if path.is_dir() {
                    folders.push((path, is_hidden));
                } else if Self::is_markdown(&path) {
                    files.push(Self {
                        slug: Self::slug(&path, folder),
                        path,
                        is_hidden,
                    });
                }
            }
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(files)
    }

    pub fn read(&self, root: &SiteRoot) -> Result<PostSource, Problem> {
        PostSource::parse(&root.read_text(&self.path)?)
            .map_err(|err| Problem::new(root.relative(&self.path), err))
    }

    /// What is in a folder, except for what other programs hide there.
    fn entries(folder: &Path) -> io::Result<Vec<PathBuf>> {
        if !folder.is_dir() {
            return Ok(Vec::new());
        }
        let mut paths = Vec::new();
        for entry in fs::read_dir(folder)? {
            let entry = entry?;
            if !entry.file_name().to_string_lossy().starts_with('.') {
                paths.push(entry.path());
            }
        }
        Ok(paths)
    }

    fn has_mark(path: &Path) -> bool {
        let name = path.file_name().unwrap_or_default();
        name.to_string_lossy().starts_with('_')
    }

    fn is_markdown(path: &Path) -> bool {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    }

    /// The name of the file, or of its folder when it is called `index.md`.
    fn slug(path: &Path, collection_folder: &Path) -> Option<Slug> {
        let folder = path.parent()?;
        let mut name = path.file_stem()?.to_string_lossy();
        if HeadingSlugger::slug(name.trim_start_matches('_')) == "index"
            && folder != collection_folder
        {
            name = folder.file_name()?.to_string_lossy();
        }
        Slug::from_file_name(name.trim_start_matches('_'))
    }
}
