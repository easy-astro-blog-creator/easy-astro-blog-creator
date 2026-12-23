//! colorfun - Palettes
//! ===================
//!
//! The shades of a color, numbered like those of Tailwind CSS.

use super::*;

/// Eleven shades of one color. The same step is equally light in every palette.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TonalPalette(Hct);

impl TonalPalette {
    #[must_use]
    pub fn new(color: Color) -> Self {
        Self(color.into())
    }

    #[must_use]
    pub fn color(self, step: PaletteStep) -> Color {
        let tone = step.tone();
        Hct { tone, ..self.0 }.into()
    }
}

/// A shade of a [`TonalPalette`], from light to dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteStep {
    S50,
    S100,
    S200,
    S300,
    S400,
    S500,
    S600,
    S700,
    S800,
    S900,
    S950,
}

impl PaletteStep {
    pub const ALL: [Self; 11] = [
        Self::S50,
        Self::S100,
        Self::S200,
        Self::S300,
        Self::S400,
        Self::S500,
        Self::S600,
        Self::S700,
        Self::S800,
        Self::S900,
        Self::S950,
    ];

    /// `950`, as in `--colors-primary-950`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::S50 => "50",
            Self::S100 => "100",
            Self::S200 => "200",
            Self::S300 => "300",
            Self::S400 => "400",
            Self::S500 => "500",
            Self::S600 => "600",
            Self::S700 => "700",
            Self::S800 => "800",
            Self::S900 => "900",
            Self::S950 => "950",
        }
    }

    const fn tone(self) -> f64 {
        match self {
            Self::S50 => 95.0,
            Self::S100 => 90.0,
            Self::S200 => 80.0,
            Self::S300 => 70.0,
            Self::S400 => 60.0,
            Self::S500 => 50.0,
            Self::S600 => 40.0,
            Self::S700 => 30.0,
            Self::S800 => 20.0,
            Self::S900 => 10.0,
            Self::S950 => 5.0,
        }
    }
}
