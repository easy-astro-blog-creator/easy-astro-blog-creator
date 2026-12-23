//! easy-abc - Browser files
//! ========================
//!
//! What `dx` has built for the browser.

use super::*;

/// `dx` puts everything into `public/` next to this program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientBuild {
    pub folder: PathBuf,
    /// The address of the module that starts the theme lab.
    pub script: String,
}

impl ClientBuild {
    pub fn find() -> Result<Self, ServerErr> {
        let program = env::current_exe().map_err(ServerErr::file("this program"))?;
        let folder = program.with_file_name("public");
        let shell = folder.join("index.html");
        let html = fs::read_to_string(&shell).map_err(ServerErr::file(&shell))?;
        let script = Self::module_script(&html).ok_or(ServerErr::NoClient(shell))?;
        Ok(Self { folder, script })
    }

    /// The script, the stylesheet and the program that the script starts, each with its address.
    pub fn files(&self) -> Result<Vec<(String, Vec<u8>)>, ServerErr> {
        let script = self.path_of(&self.script);
        let script = fs::read_to_string(&script).map_err(ServerErr::file(script))?;
        // `dx` keeps the programs of earlier builds.
        let programs = Folder::all_files(&self.folder)?
            .into_iter()
            .map(|file| file.url_path)
            .filter(|path| script.contains(path));
        [self.script.clone(), STYLESHEET.to_string()]
            .into_iter()
            .chain(programs)
            .map(|url_path| {
                let path = self.path_of(&url_path);
                let bytes = fs::read(&path).map_err(ServerErr::file(path))?;
                Ok((url_path, bytes))
            })
            .collect()
    }

    fn path_of(&self, url_path: &str) -> PathBuf {
        self.folder.join(url_path.trim_start_matches('/'))
    }

    /// `dx` writes the script's address into the page shell, its name changes with every build.
    fn module_script(html: &str) -> Option<String> {
        let (_, tag) = html.split_once(r#"<script type="module""#)?;
        let (tag, _) = tag.split_once('>')?;
        let (_, address) = tag.split_once(r#"src=""#)?;
        let (address, _) = address.split_once('"')?;
        Some(address.replacen("/./", "/", 1))
    }
}
