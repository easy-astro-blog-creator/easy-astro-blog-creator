//! easy-abc - Social links
//! =======================
//!
//! Links to the owner's profiles.

use super::*;

#[component]
pub fn SocialIcons() -> Element {
    let site = use_context::<Arc<Site>>();
    rsx! {
        for link in site.config.social_links.iter() {
            a {
                key: "{link.url}",
                href: "{link.url}",
                title: if link.platform == SocialPlatform::DiscordServer {
                    "Join our Discord server"
                } else {
                    "Connect on {link.platform:?}"
                },
                Icon { shape: IconShape::Social(link.platform) }
            }
        }
    }
}

/// The profile links in the navigation. On a wide screen they appear when the navigation opens, on a
/// phone they are behind a button.
#[component]
pub fn SocialMenu() -> Element {
    rsx! {
        div { class: "social-widget grid h-full w-full sm:hidden",
            div { class: "social-links row-start-1 row-end-2 flex content-start justify-center",
                SocialIcons {}
            }
            div { class: "row-start-2 row-end-3 flex flex-col items-center justify-start",
                span { class: "social-label max-h-max font-extralight tracking-widest", "connect" }
                hr { class: "social-label mt-2 w-full border-semantic-on-surface-variant/10" }
                Icon { class: "social-face", shape: IconShape::Face }
            }
        }
        div { class: "dropdown flex h-full w-full justify-center md:hidden",
            div {
                class: "flex h-full w-full flex-col justify-center self-center",
                role: "button",
                tabindex: "0",
                "aria-label": "Connect",
                Icon { class: "social-face self-center", shape: IconShape::Face }
            }
            div { class: "dropdown-content social-links flex", tabindex: "0", SocialIcons {} }
        }
    }
}
