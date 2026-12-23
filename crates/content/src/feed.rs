//! easy-abc-content - Feeds
//! ========================
//!
//! What news readers and search engines read instead of the pages.

use super::*;

/// `/rss.xml`
#[derive(Debug, Clone, Copy)]
pub struct RssFeed;

impl RssFeed {
    pub const PATH: &str = "/rss.xml";

    /// Lists the owner's posts, the most recently published first.
    #[must_use]
    pub fn xml(site: &Site) -> String {
        let config = &site.config;
        let mut posts: Vec<&Post> = site.posts.iter().collect();
        posts.sort_by_key(|post| Reverse(post.published));
        let items: String = posts
            .into_iter()
            .map(|post| {
                let link = config.absolute_url(&post.path());
                let description = post.description.as_deref();
                [
                    "<item>".to_owned(),
                    Xml::element("title", &post.title),
                    Xml::element("link", &link),
                    format!(r#"<guid isPermaLink="true">{}</guid>"#, Xml::escape(&link)),
                    description
                        .map(|text| Xml::element("description", text))
                        .unwrap_or_default(),
                    Xml::element("pubDate", &post.published.rfc_2822()),
                    "</item>".to_owned(),
                ]
                .concat()
            })
            .collect();
        format!(
            r#"{}<rss version="2.0"><channel>{}{}{}{items}</channel></rss>"#,
            Xml::DECLARATION,
            Xml::element("title", &config.site_title),
            Xml::element("description", &config.site_description),
            Xml::element("link", &config.absolute_url("/")),
        )
    }
}

/// `/sitemap-index.xml` and the `/sitemap-0.xml` it points to.
#[derive(Debug, Clone, Copy)]
pub struct Sitemap;

impl Sitemap {
    pub const INDEX_PATH: &str = "/sitemap-index.xml";
    pub const PAGES_PATH: &str = "/sitemap-0.xml";

    #[must_use]
    pub fn index_xml(site: &Site) -> String {
        format!(
            r#"{}<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><sitemap>{}</sitemap></sitemapindex>"#,
            Xml::DECLARATION,
            Xml::element("loc", &site.config.absolute_url(Self::PAGES_PATH)),
        )
    }

    /// Lists `paths` such as `/blog/template/` as absolute addresses, in the given order.
    #[must_use]
    pub fn pages_xml(site: &Site, paths: &[String]) -> String {
        let pages: String = paths
            .iter()
            .map(|path| {
                let location = Xml::element("loc", &site.config.absolute_url(path));
                ["<url>", &location, "</url>"].concat()
            })
            .collect();
        format!(
            r#"{}<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:news="http://www.google.com/schemas/sitemap-news/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1">{pages}</urlset>"#,
            Xml::DECLARATION,
        )
    }
}

struct Xml;

impl Xml {
    const DECLARATION: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;

    fn element(name: &str, text: &str) -> String {
        format!("<{name}>{}</{name}>", Self::escape(text))
    }

    /// Also leaves out the control characters that no XML file may contain.
    fn escape(text: &str) -> String {
        text.chars()
            .filter(
                |letter| matches!(letter, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..),
            )
            .map(|letter| match letter {
                '&' => "&amp;".to_owned(),
                '<' => "&lt;".to_owned(),
                '>' => "&gt;".to_owned(),
                '"' => "&quot;".to_owned(),
                '\'' => "&apos;".to_owned(),
                letter => letter.to_string(),
            })
            .collect()
    }
}
