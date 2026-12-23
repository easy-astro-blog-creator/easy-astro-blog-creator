//! easy-abc - Post colors
//! ======================
//!
//! Shows the color that every post has of its own.

use super::*;

/// For the `style` of an element with the class `post-color`.
pub struct PostColor;

impl PostColor {
    /// Also contains the shades of it that are readable as text on a light and on a dark page.
    pub fn style(post: &Post) -> String {
        let shades = TonalPalette::new(post.color);
        let [light, dark] =
            [PaletteStep::S600, PaletteStep::S200].map(|step| shades.color(step).to_oklch());
        let color = post.color.to_oklch();
        format!("--post-color:{color};--post-color-light:{light};--post-color-dark:{dark}")
    }
}
