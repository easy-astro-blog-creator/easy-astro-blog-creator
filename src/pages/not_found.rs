//! easy-abc - Page not found
//! =========================
//!
//! GitHub Pages shows it for every address that does not exist.

use super::*;

#[component]
pub fn NotFound() -> Element {
    rsx! {
        div { class: "my-auto flex flex-col items-center gap-4 text-center",
            h1 { class: "text-4xl", "Page not found" }
            p { "There is no page at this address." }
            a { class: "text-semantic-primary underline", href: "/blog/", "See all posts" }
        }
    }
}
