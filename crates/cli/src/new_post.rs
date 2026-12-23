//! easy-abc-cli - New posts
//! ========================
//!
//! Starts a post, ready to be written.

use super::*;

pub struct NewPost;

impl NewPost {
    /// Creates `<slug>/<slug>.md` in the blog folder and returns its path.
    pub fn create(root: &SiteRoot, title: &str) -> Result<PathBuf, CliErr> {
        let slug = Slug::from_title(title).ok_or_else(|| CliErr::NoSlug(title.to_owned()))?;
        let folder = root.blog_dir().join(slug.as_str());
        let path = folder.join(format!("{slug}.md"));
        let color = PostColors::for_new_post(root)?;
        let text = format!(
            "---\ntitle: '{}'\npubDate: {}\ncolor: '{color}'\n---\n\nWrite your post here.\n",
            title.trim().replace('\'', "''"),
            PostDate::today(),
        );
        debug_assert!(
            PostSource::parse(&text).is_ok(),
            "a new post has no mistakes"
        );
        fs::create_dir_all(&folder).map_err(CliErr::file(&folder))?;
        File::create_new(&path)
            .and_then(|mut file| file.write_all(text.as_bytes()))
            .map_err(CliErr::file(&path))?;
        Ok(path)
    }
}
