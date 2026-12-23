//! easy-abc - Head
//! ===============
//!
//! What browsers, search engines and social networks read about a page.

use super::*;

/// Addresses of generated files that pages load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageAssets {
    pub theme_css: String,
    pub theme_lab_script: String,
}

#[component]
pub fn Head(assets: PageAssets) -> Element {
    let site = use_context::<Arc<Site>>();
    let route = use_context::<Route>();
    let config = &site.config;

    let page = PageSummary::of(&route, &site);
    // The same page, search engines should only list it once.
    let listed = if route == Route::EasyReadMe {
        &Route::EasyAbout
    } else {
        &route
    };
    let url = config.absolute_url(&listed.path());
    let image_url = config.absolute_url(&page.image_url);
    let image_alt = page
        .image_alt
        .unwrap_or_else(|| "This is a hero image but no alt text was provided.".to_owned());
    let title = &page.title;
    let description = &page.description;

    rsx! {
        head {
            meta { charset: "utf-8" }
            meta {
                name: "viewport",
                content: "width=device-width, height=device-height, initial-scale=1",
            }
            title { "{title} | {config.site_title}" }
            meta { name: "description", content: "{description}" }
            if route == Route::NotFound {
                meta { name: "robots", content: "noindex" }
            } else {
                meta { name: "robots", content: "index, follow" }
                link { rel: "canonical", href: "{url}" }
            }

            meta { property: "og:title", content: "{title}" }
            meta { property: "og:type", content: if page.dates.is_some() { "article" } else { "website" } }
            meta { property: "og:url", content: "{url}" }
            meta { property: "og:description", content: "{description}" }
            meta { property: "og:site_name", content: "{config.site_title}" }
            meta { property: "og:locale", content: "en_US" }
            meta { property: "og:image", content: "{image_url}" }
            meta { property: "og:image:alt", content: "{image_alt}" }
            if let Some((published, modified)) = page.dates {
                meta { property: "article:published_time", content: published.iso_8601() }
                if let Some(modified) = modified {
                    meta { property: "article:modified_time", content: modified.iso_8601() }
                }
                meta { property: "article:author", content: "{config.full_name}" }
            }

            meta { name: "twitter:card", content: "summary_large_image" }
            if let Some(handle) = config.twitter_handle() {
                meta { name: "twitter:site", content: "{handle}" }
                meta { name: "twitter:creator", content: "{handle}" }
            }
            meta { name: "twitter:title", content: "{title}" }
            meta { name: "twitter:description", content: "{description}" }
            meta { name: "twitter:image", content: "{image_url}" }
            meta { name: "twitter:image:alt", content: "{image_alt}" }

            link { rel: "icon", r#type: "{config.favicon_type}", href: "{config.favicon_url}" }
            link {
                rel: "alternate",
                r#type: "application/rss+xml",
                title: "{config.site_title}",
                href: "/rss.xml",
            }
            // Runs before anything is shown, so a dark page never flashes white.
            script { dangerous_inner_html: include_str!("../scripts/head.js") }
            link { rel: "stylesheet", href: "{assets.theme_css}" }
            link { rel: "stylesheet", href: STYLESHEET }
            if route == Route::Theme {
                script { r#type: "module", src: "{assets.theme_lab_script}" }
            }
        }
    }
}

/// What search engines and social networks are told about a page.
struct PageSummary {
    title: String,
    description: String,
    image_url: String,
    image_alt: Option<String>,
    /// Published and last updated.
    dates: Option<(PostDate, Option<PostDate>)>,
}

impl PageSummary {
    const DESCRIPTION: PreviewSize = PreviewSize {
        lines: 4,
        chars_per_line: 45,
    };

    fn of(route: &Route, site: &Site) -> Self {
        let page = |title: &str, description: &str| Self {
            title: title.to_owned(),
            description: description.to_owned(),
            image_url: site.config.default_social_image_url.clone(),
            image_alt: None,
            dates: None,
        };
        match route {
            Route::About => Self {
                image_url: site.config.headshot_url.clone(),
                image_alt: Some(site.config.headshot_alt.clone()),
                ..page("About", &site.config.site_description)
            },
            Route::PostList(collection) => {
                let page = page("All posts", "This page is an index of all blog posts.");
                match site.posts_in(*collection).first() {
                    Some(newest) => page.with_hero_of(newest),
                    None => page,
                }
            }
            Route::Post(collection, slug) => site.post(*collection, slug).map_or_else(
                || page("", ""),
                |post| Self {
                    dates: Some((post.published, post.modified)),
                    ..page(&post.title, &post.preview(Self::DESCRIPTION)).with_hero_of(post)
                },
            ),
            Route::EasyAbout | Route::EasyReadMe => Self {
                image_url: "/easy-abc/easyHero.png".to_owned(),
                image_alt: Some("Easy logo.".to_owned()),
                ..page(
                    "EasyABC",
                    "Create and host a blog for free using GitHub Pages.",
                )
            },
            Route::Theme => page("EasyABC Theme", "Viewing and applying themes for EasyABC."),
            Route::NotFound => page("Page not found", "There is no page at this address."),
        }
    }

    fn with_hero_of(self, post: &Post) -> Self {
        match &post.hero {
            Some(hero) => Self {
                image_url: hero.image.url.clone(),
                image_alt: hero.alt.clone(),
                ..self
            },
            None => self,
        }
    }
}
