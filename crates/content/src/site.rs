//! easy-abc-content - Site
//! =======================
//!
//! Everything the pages are made of.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub config: SiteConfig,
    /// The owner's posts, the most recently changed first.
    pub posts: Vec<Post>,
    /// `None` when the section is switched off in the settings.
    pub easy: Option<EasySection>,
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
        let posts = loader.load_all(Collection::Blog);
        let easy = match &config {
            Ok(config) if config.easy_abc_enabled => EasySection::load(loader).map(Some),
            _ => Ok(None),
        };
        let ((config, posts), easy) = Problems::both(Problems::both(config, posts), easy)?;
        Ok(Self {
            config,
            posts,
            easy,
        })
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
        let easy = self.easy.iter();
        let posts = self
            .posts
            .iter()
            .chain(easy.clone().flat_map(|easy| &easy.posts));
        posts
            .flat_map(|post| &post.images)
            .chain(easy.flat_map(|easy| &easy.read_me_images))
            .map(|image| (image.url.as_str(), image))
            .collect()
    }

    /// The posts of one collection, the most recently changed first.
    #[must_use]
    pub fn posts_in(&self, collection: Collection) -> &[Post] {
        match collection {
            Collection::Blog => &self.posts,
            Collection::Easy => self.easy.as_ref().map_or(&[], |easy| &easy.posts),
        }
    }

    #[must_use]
    pub fn post(&self, collection: Collection, slug: &Slug) -> Option<&Post> {
        self.posts_in(collection)
            .iter()
            .find(|post| post.slug == *slug)
    }
}

/// The optional pages about the blog creator itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EasySection {
    pub posts: Vec<Post>,
    /// The rendered README, shown on `/easy/`.
    pub read_me: String,
    /// The images it shows.
    pub read_me_images: Vec<ImageAsset>,
}

impl EasySection {
    fn load(loader: PostLoader) -> Result<Self, Problems> {
        let posts = loader.load_all(Collection::Easy);
        let (posts, read_me) = Problems::both(posts, Self::render_read_me(loader))?;
        Ok(Self {
            posts,
            read_me: read_me.html,
            read_me_images: read_me.images,
        })
    }

    fn render_read_me(loader: PostLoader) -> Result<RenderedMarkdown, Problems> {
        let PostLoader { root, renderer, .. } = loader;
        // The page has more space than GitHub, and other addresses for the images in `public/`.
        let markdown = root
            .read_text(&root.read_me())?
            .replace("<details closed>", "<details open>")
            .replace("src=\"public/", "src=\"/");
        renderer
            .render(&markdown, root.path())
            .map_err(|err| Problems::in_markdown(SiteRoot::READ_ME, err))
    }
}
