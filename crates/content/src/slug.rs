//! easy-abc-content - Slugs
//! ========================
//!
//! The names that posts and headings have in addresses.

use super::*;

/// The last part of a post's address: `my-first-post` in `/blog/my-first-post/`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slug(String);

impl Slug {
    /// Turns the title of a new post into its address. `None` without any usable character.
    #[must_use]
    pub fn from_title(title: &str) -> Option<Self> {
        let slug = HeadingSlugger::slug(title);
        let slug = regex!("[-_]+").replace_all(&slug, "-");
        let slug = slug.trim_matches('-');
        (!slug.is_empty()).then(|| Self(slug.to_owned()))
    }

    /// Takes the name of a post's folder or file the way the original blog did, keeping its hyphens.
    /// A leading underscore is refused because it marks hidden posts.
    #[must_use]
    pub fn from_file_name(name: &str) -> Option<Self> {
        let slug = HeadingSlugger::slug(name);
        (!slug.is_empty() && !slug.starts_with('_')).then_some(Self(slug))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Slug {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Gives headings the same `id`s as GitHub and the original blog, so old links keep working.
#[derive(Debug, Default)]
pub struct HeadingSlugger {
    seen: HashMap<String, usize>,
}

impl HeadingSlugger {
    /// Lowercases, drops punctuation and replaces each space with a hyphen.
    #[must_use]
    pub fn slug(text: &str) -> String {
        let dropped = regex!(r"[^\p{Alphabetic}\p{M}\p{Nd}\p{Pc}\- ]");
        let text = text.to_lowercase();
        dropped.replace_all(&text, "").replace(' ', "-")
    }

    /// Like [`Self::slug`], but numbers repeated headings: `setup`, `setup-1`, `setup-2`.
    /// Drops one hyphen at the end, which `Why ?` has instead of the space.
    pub fn unique(&mut self, text: &str) -> String {
        let base = Self::slug(text);
        let mut candidate = base.clone();
        while self.seen.contains_key(&candidate) {
            let count = self.seen.entry(base.clone()).or_default();
            *count = count.saturating_add(1);
            candidate = format!("{base}-{count}");
        }
        self.seen.insert(candidate.clone(), 0);
        candidate.strip_suffix('-').unwrap_or(&candidate).to_owned()
    }
}
