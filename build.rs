//! easy-abc - Build script
//! =======================
//!
//! `asset!` needs the stylesheet to exist, but Tailwind CSS only writes it during `dx build` and
//! `dx serve`. An empty file lets `cargo check` and `cargo test` work on a fresh clone.

use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=build.rs");
    let stylesheet = Path::new("assets/tailwind.css");
    if !stylesheet.exists() {
        fs::create_dir_all("assets")?;
        fs::write(stylesheet, "")?;
    }
    Ok(())
}
