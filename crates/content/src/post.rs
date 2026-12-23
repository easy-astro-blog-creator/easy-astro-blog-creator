//! easy-abc-content - Posts
//! ========================
//!
//! A post with everything that its page and the lists show, and how a collection of them is
//! loaded.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Post {
    pub collection: Collection,
    pub slug: Slug,
    pub title: String,
    pub description: Option<String>,
    pub published: PostDate,
    pub modified: Option<PostDate>,
    /// `5 min read`
    pub reading_time: String,
    pub hero: Option<Hero>,
    /// Marks the post wherever it appears.
    pub color: Color,
    /// The Markdown source without front matter.
    pub body: String,
    /// The rendered body.
    pub html: String,
    /// Every image the post shows, including the hero. Some can be there twice.
    pub images: Vec<ImageAsset>,
}

impl Post {
    /// `/blog/my-first-post/`
    #[must_use]
    pub fn path(&self) -> String {
        format!("{}{}/", self.collection.index_path(), self.slug)
    }

    /// The day the post last changed. Lists are sorted by it, newest first.
    #[must_use]
    pub fn last_changed(&self) -> PostDate {
        self.modified.unwrap_or(self.published)
    }

    /// The description, or the start of the text, without Markdown and cut to `size`.
    #[must_use]
    pub fn preview(&self, size: PreviewSize) -> String {
        let text = PlainText::for_preview(self.description.as_deref().unwrap_or(&self.body));
        let room = size.lines.saturating_mul(size.chars_per_line);
        let mut preview: String = text.as_str().chars().take(room).collect();
        if preview.len() < text.as_str().len() {
            preview.push_str("...");
        }
        preview
    }

    /// Whether the title is short enough to fit on one line of a list.
    #[must_use]
    pub fn has_one_line_title(&self) -> bool {
        self.title.chars().count() < 50
    }
}

/// The two places posts come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Collection {
    /// The owner's posts.
    Blog,
    /// Posts that explain the blog creator itself.
    Easy,
}

impl Collection {
    #[must_use]
    pub fn folder(self, root: &SiteRoot) -> PathBuf {
        match self {
            Self::Blog => root.blog_dir(),
            Self::Easy => root.easy_dir(),
        }
    }

    /// `/blog/` or `/easy/blog/`
    #[must_use]
    pub const fn index_path(self) -> &'static str {
        match self {
            Self::Blog => "/blog/",
            Self::Easy => "/easy/blog/",
        }
    }
}

/// The large picture at the top of a post.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hero {
    pub image: ImageAsset,
    pub alt: Option<String>,
}

/// The space a preview has to fit into, estimated from the font size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewSize {
    pub lines: usize,
    pub chars_per_line: usize,
}

/// What it takes to turn files into posts.
#[derive(Debug, Clone, Copy)]
pub struct PostLoader<'a> {
    pub root: &'a SiteRoot,
    pub renderer: &'a MarkdownRenderer,
    pub git_dates: &'a GitDates,
    pub site_color: Color,
}

impl PostLoader<'_> {
    /// Reads and renders a whole collection, the most recently changed post first.
    pub fn load_all(self, collection: Collection) -> Result<Vec<Post>, Problems> {
        let folder = collection.folder(self.root);
        let folder_name = self.root.relative(&folder);
        let mut files = PostFile::find_all(&folder)
            .map_err(|err| Problem::new(&folder_name, format!("cannot be read: {err}")))?;
        files.retain(|file| !file.is_hidden);

        let sources = files.iter().map(|file| Ok(file.read(self.root)?));
        let mut sources = Problems::collect(sources)?;
        let front_matters = sources.iter_mut().map(|source| &mut source.front_matter);
        PostColors::new(self.site_color).complete(front_matters);

        let posts: Vec<_> = (files, sources)
            .into_par_iter()
            .map(|(file, source)| self.load(collection, &file, source))
            .collect();
        let mut posts = Problems::collect(posts)?;
        posts.sort_by_cached_key(|post| {
            let dates = (post.last_changed(), post.published);
            (Reverse(dates), post.title.clone())
        });
        let mut slugs = HashSet::new();
        if let Some(post) = posts.iter().find(|post| !slugs.insert(&post.slug)) {
            let message = format!("two posts have the address {}, rename one", post.path());
            return Err(Problem::new(folder_name, message).into());
        }
        Ok(posts)
    }

    fn load(
        self,
        collection: Collection,
        file: &PostFile,
        source: PostSource,
    ) -> Result<Post, Problems> {
        let name = self.root.relative(&file.path);
        let slug = file.slug.clone().ok_or_else(|| {
            let message = "the name needs letters or numbers for the post's address, rename it";
            Problem::new(&name, message)
        })?;
        let non_blank = |text: Option<String>| text.filter(|text| !text.trim().is_empty());
        let front = source.front_matter;
        let published = front.pub_date;
        let modified = front
            .modified_date
            .or_else(|| self.git_dates.last_change(&name));

        let hero = non_blank(front.hero_image)
            .map(|address| ImageAsset::find(file.folder(), &address))
            .transpose()
            .map_err(|err| Problem::new(&name, err).into());
        let content = self
            .renderer
            .render(&source.body, file.folder())
            .map_err(|err| Problems::in_markdown(&name, err));
        let (hero, content) = Problems::both(hero, content)?;

        let mut images = content.images;
        images.extend(hero.clone());
        Ok(Post {
            collection,
            slug,
            title: front.title,
            description: non_blank(front.description),
            published,
            modified: modified.filter(|date| *date > published),
            reading_time: PlainText::reading_time(&source.body),
            hero: hero.map(|image| Hero {
                image,
                alt: non_blank(front.hero_alt),
            }),
            color: front.color.unwrap_or(self.site_color),
            body: source.body,
            html: content.html,
            images,
        })
    }
}
