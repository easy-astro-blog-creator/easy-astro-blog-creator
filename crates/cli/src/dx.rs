//! easy-abc-cli - Dioxus
//! =====================
//!
//! Runs `dx`, the command line tool of Dioxus, which compiles the program in `src/server`. That
//! program shows the blog and writes the finished site.

use super::*;

pub struct Dx<'a>(pub &'a SiteRoot);

impl Dx<'_> {
    /// The version this project is tested with.
    pub const VERSION: &'static str = "0.7.12";
    /// Where `dx` puts the program for the finished site, in a folder that it always calls `web`.
    const PROGRAM_DIR: &'static str = "target/easy-abc";

    /// Shows the blog and keeps it up to date until the author stops it.
    pub fn serve(&self, port: NonZeroU16) -> Result<(), CliErr> {
        println!("Your blog will be at http://127.0.0.1:{port}/, the first time takes minutes.");
        self.run(&["serve", "--open", "false", "--port", &port.to_string()])
    }

    /// Writes the finished site to `folder`.
    pub fn build(&self, folder: &str) -> Result<(), CliErr> {
        self.run(&["bundle", "--release", "--out-dir", Self::PROGRAM_DIR])?;
        // `dx` does not tell when Tailwind CSS fails.
        let stylesheet = self.0.path().join("assets/tailwind.css");
        if fs::read(&stylesheet).is_ok_and(|css| css.is_empty()) {
            return Err(CliErr::NoStylesheet);
        }
        self.run_program(&["export", folder])
    }

    /// Shows the finished site until the author stops it.
    pub fn preview(&self, folder: &str, port: NonZeroU16) -> Result<(), CliErr> {
        self.run_program(&["preview", folder, &format!("127.0.0.1:{port}")])
    }

    fn run(&self, arguments: &[&str]) -> Result<(), CliErr> {
        let status = Command::new("dx")
            .args(arguments)
            .arg("--server")
            // Without the warning that `dx` is newer than the library, which is fine.
            .env("DIOXUS_LOG", "error,dx=info,dx::workspace=off")
            .current_dir(self.0.path())
            .status()
            .map_err(|_| CliErr::DxMissing)?;
        status.success().then_some(()).ok_or(CliErr::Dx)
    }

    fn run_program(&self, arguments: &[&str]) -> Result<(), CliErr> {
        let program = self.0.path().join(Self::PROGRAM_DIR).join("web/server");
        let program = program.with_extension(EXE_EXTENSION);
        let status = Command::new(&program)
            .args(arguments)
            // Cargo leaves this behind. Dioxus takes it for a sign of an unfinished build, and
            // pages would link to the source of the stylesheet.
            .env_remove("CARGO_MANIFEST_DIR")
            .current_dir(self.0.path())
            .status()
            .map_err(CliErr::file(program))?;
        status.success().then_some(()).ok_or(CliErr::Program)
    }
}
