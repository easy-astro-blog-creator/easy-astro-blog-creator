//! easy-abc - Post page
//! ====================
//!
//! One post with its picture and dates.

use super::*;

#[component]
pub fn PostPage(collection: Collection, slug: Slug) -> Element {
    let site = use_context::<Arc<Site>>();
    let Some(post) = site.post(collection, &slug) else {
        return rsx! {};
    };
    rsx! {
        article { class: "post-color", style: PostColor::style(post),
            div { class: "flex w-full flex-col items-center pt-4 pb-2 text-center md:w-7/12 lg:w-8/12",
                if let Some(hero) = &post.hero {
                    div {
                        class: "shadow-gradient mb-8 flex rounded-xl md:max-w-[77%] lg:max-w-[66%]",
                        // The classes of the picture calculate its width from this before it has loaded.
                        style: hero
                            .image
                            .size
                            .map(|ImageSize { width, height }| {
                                format!("--width:{width}px;--ratio:{width}/{height}")
                            }),
                        PostImage {
                            class: "rounded-xl md:max-h-[45vh] md:w-[min(var(--width),45vh*var(--ratio))] lg:max-h-[39vh] lg:w-[min(var(--width),39vh*var(--ratio))]",
                            image: hero.image.clone(),
                            alt: hero.alt.clone(),
                        }
                    }
                }
                h1 { class: "max-w-full sm:text-xl md:text-4xl", "{post.title}" }
                div { class: "flex items-center space-x-4 pt-4 pb-2 pl-2 text-sm",
                    div { "{post.reading_time}" }
                    div { "·" }
                    div { "Published on ", PostDay { date: post.published } }
                    if let Some(modified) = post.modified {
                        div { "·" }
                        div { class: "italic", "Updated on ", PostDay { date: modified } }
                    }
                }
                hr { class: "mt-4 mb-8 w-full rounded-full border-2 border-post md:w-[66%]" }
            }
            div {
                id: "article-text",
                class: "prose prose-customTheme max-w-none",
                dangerous_inner_html: "{post.html}",
            }
        }
    }
}
