//! easy-abc-content - Dates
//! ========================
//!
//! Posts are dated, not timed.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a date, write it like 2024-03-24")]
pub struct PostDateErr(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub struct PostDate(Date);

impl PostDate {
    /// Today in the time zone of this computer.
    #[must_use]
    pub fn today() -> Self {
        Self(ZonedDateTime::now().date())
    }

    #[must_use]
    pub fn year(self) -> i16 {
        self.0.year()
    }

    /// `2024-03-24T00:00:00.000Z`, for `<time datetime>` and social previews.
    #[must_use]
    pub fn iso_8601(self) -> String {
        format!("{}T00:00:00.000Z", self.0)
    }

    /// `Sun, 24 Mar 2024 00:00:00 GMT`, for the RSS feed.
    #[must_use]
    pub fn rfc_2822(self) -> String {
        format!("{} 00:00:00 GMT", self.0.strftime("%a, %d %b %Y"))
    }

    /// `Mar 24, 2024`, for readers.
    #[must_use]
    pub fn long(self) -> String {
        self.0.strftime("%b %-d, %Y").to_string()
    }
}

/// `2024-03-24`, the form used in front matter.
impl fmt::Display for PostDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Accepts a plain date or a timestamp, of which only the day counts as it is written.
impl FromStr for PostDate {
    type Err = PostDateErr;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();
        // The parser of dates refuses the `Z` of a time in UTC.
        text.strip_suffix(['Z', 'z'])
            .unwrap_or(text)
            .parse::<Date>()
            .map(Self)
            .map_err(|_| PostDateErr(text.to_owned()))
    }
}

impl TryFrom<String> for PostDate {
    type Error = PostDateErr;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}
