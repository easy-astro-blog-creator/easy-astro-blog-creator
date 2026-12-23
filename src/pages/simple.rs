//! easy-abc - Simple pages
//! =======================
//!
//! The pages that show no posts.

use super::*;

/// Explains the blog creator.
#[component]
pub fn ReadMe() -> Element {
    let site = use_context::<Arc<Site>>();
    let html = site
        .easy
        .as_ref()
        .map(|easy| easy.read_me.clone())
        .unwrap_or_default();
    rsx! {
        article {
            div {
                id: "article-text",
                class: "prose prose-customTheme max-w-none",
                dangerous_inner_html: html,
            }
        }
    }
}

/// The theme lab as plain markup. The browser program replaces it with one that works.
#[component]
pub fn ThemePage() -> Element {
    let theme = use_context::<Arc<Site>>().config.theme;
    rsx! {
        div {
            id: ThemeLabProps::CONTAINER_ID,
            class: "flex w-full grow flex-col items-center justify-around md:w-[67svw]",
            "data-primary": "{theme.primary}",
            "data-variant": theme.variant.name(),
            ThemeLab { initial: theme }
        }
    }
}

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
