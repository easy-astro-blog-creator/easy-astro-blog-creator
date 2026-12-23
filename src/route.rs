//! easy-abc - Routes
//! =================
//!
//! Every page and its address.

use easy_abc_content::{Post, Site, Slug};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    About,
    PostList,
    Post(Slug),
    NotFound,
}

impl Route {
    /// The pages that exist for this site, sorted by address. The error page has no address of its own
    /// and is left out.
    pub fn all(site: &Site) -> Vec<Self> {
        let mut routes = vec![Self::About, Self::PostList];
        routes.extend(site.posts.iter().map(|post| Self::Post(post.slug.clone())));
        routes.sort_by_cached_key(Self::path);
        routes
    }

    /// Looks up an address, with or without the slash at its end.
    pub fn find(site: &Site, path: &str) -> Option<Self> {
        let path = path.trim_end_matches('/');
        Self::all(site)
            .into_iter()
            .find(|route| route.path().trim_end_matches('/') == path)
    }

    /// The address, always with a slash at the end so that GitHub Pages serves it without a redirect.
    pub fn path(&self) -> String {
        match self {
            Self::About => "/".to_owned(),
            Self::PostList => Post::INDEX_PATH.to_owned(),
            Self::Post(slug) => format!("{}{slug}/", Post::INDEX_PATH),
            Self::NotFound => "/404.html".to_owned(),
        }
    }

    /// The file that holds the page in the static site.
    pub fn file(&self) -> String {
        let path = self.path();
        if path.ends_with('/') {
            path + "index.html"
        } else {
            path
        }
    }
}
