//! colorfun - Colors
//! =================
//!
//! A color and its text.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a color, write it like #40a1e6")]
pub struct ColorErr(String);

/// Red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color(pub [u8; 3]);

/// Reads `#40a1e6` and `#4ae`, also without the `#`.
impl FromStr for Color {
    type Err = ColorErr;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.trim().trim_start_matches('#');
        let digits: String = match digits.len() {
            3 => digits.chars().flat_map(|digit| [digit; 2]).collect(),
            6 => digits.to_owned(),
            _ => return Err(ColorErr(text.to_owned())),
        };
        let number = u32::from_str_radix(&digits, 16).map_err(|_| ColorErr(text.to_owned()))?;
        let [_, channels @ ..] = number.to_be_bytes();
        Ok(Self(channels))
    }
}

/// Writes `#40a1e6`.
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [red, green, blue] = self.0;
        write!(f, "#{red:02x}{green:02x}{blue:02x}")
    }
}
