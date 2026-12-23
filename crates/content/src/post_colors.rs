//! easy-abc-content - Post colors
//! ==============================
//!
//! Every post has a color of its own that looks as different as possible from the color of the
//! site and from those of all older posts.

use super::*;

pub struct PostColors(DistinctColors);

impl PostColors {
    #[must_use]
    pub fn new(site_color: Color) -> Self {
        let mut colors = DistinctColors::new(0.0);
        colors.avoid(site_color);
        Self(colors)
    }

    /// Gives a color to every post without one. The oldest post is the first, so that a new one
    /// never changes the others.
    pub fn complete<'a>(&mut self, posts: impl Iterator<Item = &'a mut FrontMatter>) {
        let mut posts: Vec<_> = posts.collect();
        posts.sort_by_key(|post| post.pub_date);
        let taken: HashSet<Color> = posts.iter().filter_map(|post| post.color).collect();
        for post in posts {
            match post.color {
                Some(color) => self.0.avoid(color),
                None => post.color = self.0.find(|color| !taken.contains(color)),
            }
        }
    }

    /// A color for a post that is about to be written. Hidden posts keep theirs too.
    pub fn for_new_post(root: &SiteRoot) -> Result<Color, Problems> {
        let site_color = SiteConfig::load(root)?.theme.primary;
        let mut colors = Self::new(site_color);
        let files = PostFile::find_all(&root.blog_dir()).unwrap_or_default();
        let sources = files.iter().filter_map(|file| file.read(root).ok());
        let mut posts: Vec<_> = sources.map(|source| source.front_matter).collect();
        colors.complete(posts.iter_mut());
        Ok(colors.0.next().unwrap_or(site_color))
    }
}
