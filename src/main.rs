//! easy-abc - The blog
//! ===================
//!
//! Renders every page to a static file.

#![expect(clippy::empty_enums, reason = "`#[component]` makes them")]

mod components;
mod pages;
mod route;
mod server;

use dioxus::prelude::*;

/// Tailwind's output.
#[expect(
    clippy::volatile_composites,
    reason = "`asset!` keeps the compiler from leaving the address out"
)]
const STYLESHEET: Asset = asset!("/assets/tailwind.css");

fn main() -> std::process::ExitCode {
    server::Command::run()
}
