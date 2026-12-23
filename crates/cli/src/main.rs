//! easy-abc-cli - The `cargo blog` command
//! =======================================
//!
//! Everything that an author, or the GitHub workflow for them, does with a blog.

#![expect(
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "the terminal is how this program talks to the author"
)]

mod cli;
mod dx;
mod error;
mod new_post;

use std::{
    env::{self, consts::EXE_EXTENSION},
    fs::{self, File},
    io::{self, Write},
    num::NonZeroU16,
    path::PathBuf,
    process::{Command, ExitCode},
};

use clap::Parser;
use easy_abc_content::{
    MarkdownRenderer, PostColors, PostDate, PostSource, Problems, Site, SiteRoot, SiteRootErr, Slug,
};

use self::{cli::Cli, dx::Dx, error::CliErr, new_post::NewPost};

fn main() -> ExitCode {
    let Err(err) = Cli::parse().run() else {
        return ExitCode::SUCCESS;
    };
    eprintln!("{err}");
    if env::var_os("GITHUB_ACTIONS").is_some() {
        // GitHub also shows this at the top of the run.
        println!("::error::{}", err.to_string().replace('\n', "%0A"));
    }
    ExitCode::FAILURE
}
