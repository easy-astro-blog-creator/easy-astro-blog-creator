//! easy-abc-content - Front matter
//! ===============================
//!
//! How the file of a post is read: settings at the top, Markdown below them.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum FrontMatterErr {
    #[error(
        "the file has to begin with a line `---`, then come the settings of the post, such as \
         `title: 'My post'` and `pubDate: 2024-03-24`, and another line `---`"
    )]
    Missing,
    #[error(
        "the settings at the top cannot be read. Text with special characters needs quotation \
         marks, as in `title: \"It's my post\"`.\n{0}"
    )]
    Unreadable(String),
}

/// A post as it is written on disk.
#[derive(Debug)]
pub struct PostSource {
    pub front_matter: FrontMatter,
    /// The Markdown below the settings.
    pub body: String,
}

impl PostSource {
    pub fn parse(text: &str) -> Result<Self, FrontMatterErr> {
        let (yaml, body) = Self::split(text).ok_or(FrontMatterErr::Missing)?;
        // The blank line stands for the opening `---`, so that line numbers match the file.
        let front_matter = serde_saphyr::from_str(&format!("\n{yaml}")).map_err(|err| {
            FrontMatterErr::Unreadable(err.render_with_formatter(&UserMessageFormatter))
        })?;
        Ok(Self {
            front_matter,
            body: body.to_owned(),
        })
    }

    /// Separates the lines between the two `---` from the Markdown below them.
    #[must_use]
    pub fn split(text: &str) -> Option<(&str, &str)> {
        let text = text.strip_prefix("---\n")?;
        text.split_once("\n---\n")
            .or_else(|| Some((text.strip_suffix("\n---")?, "")))
    }
}

/// The settings at the top of a post.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FrontMatter {
    pub title: String,
    pub description: Option<String>,
    pub pub_date: PostDate,
    pub modified_date: Option<PostDate>,
    pub hero_image: Option<String>,
    pub hero_alt: Option<String>,
    /// The post's own color. Posts without one get it from [`PostColors`](crate::PostColors).
    #[serde(default, deserialize_with = "FrontMatter::read_color")]
    pub color: Option<Color>,
}

impl FrontMatter {
    fn read_color<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Color>, D::Error> {
        // Without quotes, everything after `#` is a comment.
        let text = Option::<String>::deserialize(value)?.unwrap_or_default();
        text.parse().map(Some).map_err(|_| {
            de::Error::custom(format!(
                "`{text}` is not a color, write it like `color: '#40a1e6'`"
            ))
        })
    }
}
