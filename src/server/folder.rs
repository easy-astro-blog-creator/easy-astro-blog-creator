//! easy-abc - Folders
//! ==================
//!
//! The files of a folder and the addresses they have on the site.

use super::*;

/// Lists the files of a folder and its subfolders, sorted by address.
pub struct Folder;

impl Folder {
    /// `dx` puts the stylesheet into `public/` next to this program.
    pub fn built_by_dx() -> Result<PathBuf, ServerErr> {
        let program = env::current_exe().map_err(ServerErr::file("this program"))?;
        Ok(program.with_file_name("public"))
    }

    pub fn all_files(folder: &Path) -> Result<Vec<FolderFile>, ServerErr> {
        Self::files(folder, |_, _| true)
    }

    /// Everything in `public/` that readers may see: not the settings, not hidden posts and nothing
    /// else whose name starts with an underscore or a dot, apart from the folder in which other sites look
    /// for proofs of ownership.
    pub fn published_files(root: &SiteRoot) -> Result<Vec<FolderFile>, ServerErr> {
        let settings = root.config_file();
        Self::files(&root.public_dir(), |path, name| {
            name == ".well-known" || !name.starts_with(['_', '.']) && path != settings
        })
    }

    /// Serves a finished site the way GitHub Pages does. Files are looked up among those that exist, so
    /// no address can reach outside the folder.
    pub fn answer(folder: &Path, path: &str) -> Response {
        let files = match Self::all_files(folder) {
            Ok(files) => files,
            Err(err) => {
                return (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response();
            }
        };
        let response = |path: &str| {
            let file = files.iter().find(|file| file.url_path == path)?;
            Some(MediaType::respond_with_file(&file.source))
        };
        response(path)
            .or_else(|| response(&format!("{}/index.html", path.trim_end_matches('/'))))
            .or_else(|| Some((StatusCode::NOT_FOUND, response("/404.html")?).into_response()))
            .unwrap_or_else(|| StatusCode::NOT_FOUND.into_response())
    }

    fn files(
        folder: &Path,
        keep: impl Fn(&Path, &str) -> bool,
    ) -> Result<Vec<FolderFile>, ServerErr> {
        let mut files = Vec::new();
        let mut folders = vec![(folder.to_path_buf(), String::new())];
        while let Some((folder, url_path)) = folders.pop() {
            for entry in fs::read_dir(&folder).map_err(ServerErr::file(&folder))? {
                let entry = entry.map_err(ServerErr::file(&folder))?;
                let source = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                if !keep(&source, &name) {
                    continue;
                }
                let url_path = format!("{url_path}/{name}");
                // Windows sends this along with the listing, asking for every file is much slower.
                let metadata = match entry.metadata() {
                    Ok(metadata) if metadata.is_symlink() => fs::metadata(&source),
                    metadata => metadata,
                };
                if metadata.as_ref().is_ok_and(fs::Metadata::is_dir) {
                    folders.push((source, url_path));
                } else {
                    let modified = metadata.and_then(|metadata| metadata.modified()).ok();
                    files.push(FolderFile {
                        url_path,
                        source,
                        modified,
                    });
                }
            }
        }
        files.sort();
        Ok(files)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct FolderFile {
    /// `/fonts/REM.ttf`
    pub url_path: String,
    pub source: PathBuf,
    /// The last change, if the system knows it.
    pub modified: Option<SystemTime>,
}
