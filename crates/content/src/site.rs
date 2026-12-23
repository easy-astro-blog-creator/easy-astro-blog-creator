//! easy-abc-content - Site
//! =======================
//!
//! Everything the pages are made of.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub config: SiteConfig,
    /// The most recently changed first.
    pub posts: Vec<Post>,
}

impl Site {
    /// Reads and renders everything. The renderer is passed in because it is slow to create.
    pub fn load(root: &SiteRoot, renderer: &MarkdownRenderer) -> Result<Self, Problems> {
        let config = SiteConfig::load(root).map_err(Problems::from);
        let loader = PostLoader {
            root,
            renderer,
            git_dates: &GitDates::read(root),
            // With broken settings, the posts are only read to find their problems.
            site_color: config
                .as_ref()
                .map_or(Color([0; 3]), |config| config.theme.primary),
        };
        let posts = loader.load_all();
        let (config, posts) = Problems::both(config, posts)?;
        Ok(Self { config, posts })
    }

    /// Converts every image, because only this finds a damaged one.
    pub fn check_images(&self, root: &SiteRoot) -> Result<(), Problems> {
        let results: Vec<_> = self
            .images()
            .into_par_iter()
            .map(|(_, image)| match image.published() {
                Ok(_) => Ok(()),
                Err(err) => Err(Problem::new(root.relative(&image.source), err).into()),
            })
            .collect();
        Problems::collect(results).map(drop)
    }

    /// Every image that has to be published, by its address.
    #[must_use]
    pub fn images(&self) -> BTreeMap<&str, &ImageAsset> {
        self.posts
            .iter()
            .flat_map(|post| &post.images)
            .map(|image| (image.url.as_str(), image))
            .collect()
    }

    #[must_use]
    pub fn post(&self, slug: &Slug) -> Option<&Post> {
        self.posts.iter().find(|post| post.slug == *slug)
    }
}
