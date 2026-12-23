//! easy-abc - Home page
//! ====================
//!
//! Recent posts and a few words about the owner.

use super::*;

#[component]
pub fn About() -> Element {
    let site = use_context::<Arc<Site>>();
    let config = &site.config;
    let has_pictures = site.posts.iter().any(|post| post.hero.is_some());
    rsx! {
        div { class: "flex flex-col items-center justify-start sm:w-full sm:pt-8 md:w-8/12",
            if has_pictures {
                Carousel {}
            }
            div {
                class: "mt-4 flex w-full rounded-xl border-4 border-semantic-on-surface-variant p-4 sm:flex-col sm:items-center sm:justify-center md:flex-row",
                class: if has_pictures { "md:h-[35%] lg:h-[25%]" },
                div { class: "flex rounded-xl sm:w-7/12 md:h-full md:w-2/12",
                    img {
                        class: "w-full rounded-xl object-cover",
                        src: "{config.headshot_url}",
                        alt: "{config.headshot_alt}",
                    }
                }
                div { class: "mx-auto flex flex-col justify-between sm:w-full sm:items-center sm:pt-3 md:h-full md:w-9/12 md:pl-8",
                    div { class: "flex h-full flex-col sm:items-center",
                        h1 { class: "text-xl font-bold text-semantic-on-surface-variant", "About {config.first_name}" }
                        p { class: "line-clamp-3 pt-3 whitespace-pre-line sm:line-clamp-6 sm:w-11/12 sm:text-center sm:text-sm",
                            "{config.about_me}"
                        }
                        div { class: "about-links flex items-center gap-2 pt-3 text-2xl text-semantic-on-surface-variant sm:flex-wrap sm:justify-center md:mt-auto md:mb-0",
                            span { class: "text-xs", "Connect:" }
                            SocialIcons {}
                        }
                    }
                }
            }
        }
    }
}
