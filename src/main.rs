//! easy-abc - The blog
//! ===================
//!
//! Two programs. The one for this computer renders every page to a static file, the one for the browser
//! makes the theme page interactive.

#![expect(clippy::empty_enums, reason = "`#[component]` makes them")]

mod theme_lab;

#[cfg(target_family = "wasm")]
mod client;
#[cfg(not(target_family = "wasm"))]
mod components;
#[cfg(not(target_family = "wasm"))]
mod pages;
#[cfg(not(target_family = "wasm"))]
mod route;
#[cfg(not(target_family = "wasm"))]
mod server;

use dioxus::prelude::*;

/// Tailwind's output. Both programs refer to it, which is how `dx` knows that it has to be published.
#[cfg_attr(
    target_family = "wasm",
    expect(
        dead_code,
        reason = "the browser finds the stylesheet through the page"
    )
)]
#[expect(
    clippy::volatile_composites,
    reason = "`asset!` keeps the compiler from leaving the address out"
)]
const STYLESHEET: Asset = asset!("/assets/tailwind.css");

/// `dx serve` only notices changes of files that the browser's program is made of.
#[cfg(target_family = "wasm")]
const _: [&str; 3] = [
    include_str!("scripts/head.js"),
    include_str!("scripts/live_reload.js"),
    include_str!("scripts/page.js"),
];

#[cfg(target_family = "wasm")]
fn main() {
    client::Client::start();
}

#[cfg(not(target_family = "wasm"))]
fn main() -> std::process::ExitCode {
    server::Command::run()
}
