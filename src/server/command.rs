//! easy-abc - Commands
//! ===================
//!
//! What this program was started for.

use super::*;

pub struct Command;

impl Command {
    pub fn run() -> ExitCode {
        let arguments: Vec<String> = env::args().skip(1).collect();
        let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
        let result = match arguments.as_slice() {
            // By `cargo blog build`.
            ["export", folder] => Self::export(Path::new(folder)),
            // By `cargo blog preview`.
            ["preview", folder, address] => Self::preview(folder.into(), address),
            // By `dx serve`.
            _ => DevServer::serve(),
        };
        let Err(err) = result else {
            return ExitCode::SUCCESS;
        };
        eprintln!("{err}");
        ExitCode::FAILURE
    }

    fn export(folder: &Path) -> Result<(), ServerErr> {
        let root = SiteRoot::find(Path::new("."))?;
        let site = Arc::new(Site::load(&root, &MarkdownRenderer::new())?);
        let client = ClientBuild::find()?;
        let export = Export {
            root: &root,
            client: &client,
            renderer: &Renderer::new(site, &client, None),
            folder,
        };
        let pages = export.write()?;
        println!("{} pages written to {}", pages.len(), folder.display());
        Ok(())
    }

    fn preview(folder: PathBuf, address: &str) -> Result<(), ServerErr> {
        println!("The finished blog is at http://{address}/, press Ctrl+C to stop.");
        LocalServer::new(move |path| Folder::answer(&folder, path)).listen(address)
    }
}
