//! easy-abc-cli - Commands
//! =======================
//!
//! What an author can type, and what it starts.

use super::*;

/// Write, check and publish your blog
#[derive(Debug, Parser)]
#[command(name = "cargo blog", bin_name = "cargo blog", version)]
pub enum Cli {
    /// Show the blog on this computer and update it while you write
    Dev {
        /// The last part of the address, `http://127.0.0.1:<PORT>/`
        #[arg(long, default_value = "4321")]
        port: NonZeroU16,
    },
    /// Start a new post
    New {
        /// Its title, in quotes if it has special characters
        #[arg(required = true)]
        title: Vec<String>,
    },
    /// Look for mistakes in the settings and posts
    Check,
    /// Write the finished site to the folder `dist`
    Build,
    /// Build the finished site and show it on this computer
    Preview {
        /// The last part of the address, `http://127.0.0.1:<PORT>/`
        #[arg(long, default_value = "4321")]
        port: NonZeroU16,
    },
}

impl Cli {
    const DIST: &'static str = "dist";

    pub fn run(self) -> Result<(), CliErr> {
        let current = env::current_dir().map_err(CliErr::file("the current folder"))?;
        let root = SiteRoot::find(&current)?;
        let dx = Dx(&root);
        match self {
            Self::Dev { port } => dx.serve(port),
            Self::New { title } => {
                let file = NewPost::create(&root, &title.join(" "))?;
                println!("Your new post is in {}", root.relative(&file));
                Ok(())
            }
            Self::Check => {
                Self::check(&root)?;
                println!("No mistakes found");
                Ok(())
            }
            Self::Build => {
                Self::check(&root)?;
                dx.build(Self::DIST)
            }
            Self::Preview { port } => {
                Self::check(&root)?;
                dx.build(Self::DIST)?;
                dx.preview(Self::DIST, port)
            }
        }
    }

    /// Finds the mistakes of the author before everything is compiled, which takes much longer.
    fn check(root: &SiteRoot) -> Result<(), CliErr> {
        let site = Site::load(root, &MarkdownRenderer::new())?;
        Ok(site.check_images(root)?)
    }
}
