//! easy-abc - Carousel
//! ===================
//!
//! The newest posts that have a picture, one at a time.

use super::*;

#[component]
pub fn Carousel() -> Element {
    // On a tablet, there is no room for the numbers of more posts.
    const MAX_SLIDES: usize = 10;

    let site = use_context::<Arc<Site>>();
    let slides: Vec<(&Post, &Hero)> = site
        .posts
        .iter()
        .filter_map(|post| Some((post, post.hero.as_ref()?)))
        .take(MAX_SLIDES)
        .collect();
    let count = slides.len();
    rsx! {
        div { class: "flex w-full flex-col items-center rounded-xl border-4 border-semantic-on-surface-variant text-semantic-on-surface-variant md:h-[30rem] lg:h-[40rem]",
            span { class: "py-2 text-xs tracking-[.4rem] text-semantic-on-background", "recent posts" }
            div { class: "carousel",
                for (index , (post , hero)) in slides.iter().enumerate() {
                    div {
                        key: "{post.slug}",
                        id: "item_{index}",
                        class: "post-color carousel-item carousel-background-gradient relative w-full",
                        style: PostColor::style(post),
                        div { class: "z-[-1] flex h-full w-full overflow-hidden",
                            PostImage {
                                class: "h-full w-full object-cover opacity-100 blur-2xl brightness-[125%] saturate-[55%] dark:brightness-100 dark:invert dark:saturate-50",
                                image: hero.image.clone(),
                                alt: hero.alt.clone(),
                            }
                        }
                        div { class: "absolute left-0 h-full w-full py-6 sm:px-10 md:px-20",
                            a {
                                class: "z-[3] flex h-full items-center justify-center text-left font-bold text-semantic-on-background hover:underline",
                                href: post.path(),
                                span { class: "rounded-xl border-l-8 border-post bg-semantic-surface-variant/50 break-words sm:border-l-4 sm:z-[-1] sm:line-clamp-6 sm:px-2 sm:text-[1.7rem] sm:underline md:z-[3] md:line-clamp-4 md:px-8 md:text-[3.3rem] lg:text-[4.4rem]",
                                    "{post.title}"
                                }
                            }
                        }
                        div { class: "absolute top-1/2 right-1 left-1 -translate-y-1/2 justify-between sm:hidden md:flex",
                            a {
                                class: "carousel-button bg-semantic-background/20 hover:bg-semantic-on-background/30",
                                href: "#item_{(index + count - 1) % count}",
                                "aria-label": "Previous post",
                                "❮"
                            }
                            a {
                                class: "carousel-button bg-semantic-background/20 hover:bg-semantic-on-background/30",
                                href: "#item_{(index + 1) % count}",
                                "aria-label": "Next post",
                                "❯"
                            }
                        }
                        // On a phone the posts are swiped, the arrows only show that there are more.
                        div {
                            class: "pointer-events-none absolute top-1/2 right-1 left-1 flex -translate-y-1/2 justify-between md:hidden",
                            "aria-hidden": "true",
                            span { class: "carousel-button", "❮" }
                            span { class: "carousel-button", "❯" }
                        }
                    }
                }
            }
            div { class: "flex w-full justify-center gap-2 py-1 sm:hidden",
                for (index , (post , _)) in slides.iter().enumerate() {
                    a {
                        key: "{index}",
                        class: "post-color carousel-number hover:bg-semantic-on-background/20",
                        style: PostColor::style(post),
                        href: "#item_{index}",
                        span { class: "border-b-4 border-post pb-1", "{index + 1}" }
                    }
                }
            }
        }
    }
}
