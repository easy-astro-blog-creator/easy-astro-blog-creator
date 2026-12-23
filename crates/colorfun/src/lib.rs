//! colorfun - Color themes
//! =======================
//!
//! Generates light and dark themes from one color, and picks random colors that are easy to tell apart.

#![expect(
    clippy::imprecise_flops,
    clippy::suboptimal_flops,
    reason = "the numbers must be the same as in the libraries that this code is ported from"
)]

mod color;
mod distinct;
mod hct;
mod palette;
mod scheme;
mod spaces;
mod theme;

use std::{array, collections::HashSet, f64::consts::TAU, fmt, ops::RangeInclusive, str::FromStr};

use libm::{atan2, cbrt, cos, exp, pow, sin};

use self::{
    hct::Hct,
    scheme::KeyColors,
    spaces::{LinearRgb, Oklab},
};

pub use self::{
    color::{Color, ColorErr},
    distinct::DistinctColors,
    palette::{PaletteStep, TonalPalette},
    scheme::{SchemeVariant, SchemeVariantErr},
    spaces::Oklch,
    theme::{PaletteName, SemanticRole, Theme},
};
