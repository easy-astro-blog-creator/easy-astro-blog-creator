//! easy-abc - Post list
//! ====================
//!
//! All posts of a collection, the most recently changed first.

use super::*;

#[component]
pub fn PostList(collection: Collection) -> Element {
    let site = use_context::<Arc<Site>>();
    if site.posts_in(collection).is_empty() {
        return rsx! {
            p { class: "my-auto", "No posts yet." }
        };
    }
    rsx! {
        ul { class: "post-list flex w-full list-none flex-col items-start py-4 md:w-[70svw] md:px-[7svw]",
            for post in site.posts_in(collection) {
                PostListItem { key: "{post.slug}", post: post.clone() }
            }
        }
    }
}

#[component]
fn PostListItem(post: Post) -> Element {
    // A phone fits more lines, but shorter ones.
    let narrow = post.preview(PreviewSize {
        lines: 4,
        chars_per_line: 45,
    });
    let (narrow_lines, wide_lines, wide) = if post.has_one_line_title() {
        (
            "line-clamp-4",
            "line-clamp-2 lg:line-clamp-3",
            post.preview(PreviewSize {
                lines: 3,
                chars_per_line: 100,
            }),
        )
    } else {
        (
            "line-clamp-3",
            "line-clamp-2",
            post.preview(PreviewSize {
                lines: 2,
                chars_per_line: 100,
            }),
        )
    };
    rsx! {
        li {
            class: "post-color group/item relative flex h-[11rem] w-full flex-col md:h-[12.5rem]",
            style: PostColor::style(&post),
            div { class: "absolute top-1 bottom-5 -left-2 w-1 rounded-full bg-post md:-left-5" }
            a {
                class: "group flex h-full items-center justify-between hover:no-underline md:min-w-full",
                href: post.path(),
                div { class: "flex h-full w-full flex-col justify-start",
                    div { class: "text-xs font-medium text-semantic-on-background/65",
                        PostDay { date: post.last_changed() }
                    }
                    div { class: "flex h-[6.5rem] w-full justify-between md:h-[6rem]",
                        div { class: "flex w-max flex-col",
                            h1 { class: "line-clamp-2 text-base font-semibold sm:leading-5 break-words group-hover:text-semantic-primary md:shrink-0 md:text-lg md:font-bold md:hyphens-auto",
                                "{post.title}"
                            }
                            p { class: "text-xs md:hidden {narrow_lines}", "{narrow}" }
                            p { class: "text-sm sm:hidden {wide_lines}", "{wide}" }
                        }
                        div { class: "ml-6 aspect-square h-full shrink-0 rounded-xl p-1 md:m-1 md:ml-12 md:h-[140%] md:p-0 md:group-hover:shadow-gradient",
                            if let Some(hero) = post.hero.clone() {
                                PostImage {
                                    class: "h-full rounded-xl object-cover",
                                    image: hero.image,
                                    alt: hero.alt,
                                }
                            } else {
                                div { class: "h-full w-full rounded-xl bg-post/20" }
                            }
                        }
                    }
                    div { class: "mt-3 mb-auto text-xs font-normal text-semantic-on-background/70 italic md:mt-6 md:text-semantic-on-background/65",
                        "{post.reading_time}"
                    }
                }
            }
            hr { class: "mt-auto mb-1.5 w-full border-semantic-on-surface-variant/10 group-last/item:hidden md:mb-3" }
        }
    }
}
