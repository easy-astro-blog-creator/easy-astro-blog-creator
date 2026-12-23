//! colorfun - Schemes
//! ==================
//!
//! How the other colors of a theme follow from the primary one. The numbers come from
//! `@material/material-color-utilities`, see `NOTICE.md`.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a theme variant, use neutral, vibrant, complementary, triadic or analogous")]
pub struct SchemeVariantErr(String);

/// How the secondary and tertiary colors are derived from the primary one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SchemeVariant {
    Neutral,
    Vibrant,
    Complementary,
    Triadic,
    Analogous,
}

impl SchemeVariant {
    pub const ALL: [Self; 5] = [
        Self::Neutral,
        Self::Vibrant,
        Self::Complementary,
        Self::Triadic,
        Self::Analogous,
    ];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Vibrant => "vibrant",
            Self::Complementary => "complementary",
            Self::Triadic => "triadic",
            Self::Analogous => "analogous",
        }
    }
}

impl FromStr for SchemeVariant {
    type Err = SchemeVariantErr;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.name().eq_ignore_ascii_case(text.trim()))
            .ok_or_else(|| SchemeVariantErr(text.to_owned()))
    }
}

/// The hue and chroma of each group of colors in a theme, with the tone that shows it best.
pub struct KeyColors {
    primary: Hct,
    secondary: Hct,
    tertiary: Hct,
    neutral: Hct,
    neutral_variant: Hct,
    error: Hct,
}

impl KeyColors {
    pub fn new(Theme { primary, variant }: Theme) -> Self {
        let source = Hct::from(primary);
        let key = |chroma| Hct::key_color(source.hue, chroma);
        let turned_key = |degrees, chroma| Hct::key_color((source.hue + degrees) % 360.0, chroma);
        let harmony = |second, third| {
            let [second, third] = [second, third].map(|degrees| {
                let color = primary.to_oklch();
                let hue = color.hue.map(|hue| (hue + degrees) % 360.0);
                Color::from_oklch(Oklch { hue, ..color }).into()
            });
            [source, second, third, key(4.0), key(8.0)]
        };
        let [primary, secondary, tertiary, neutral, neutral_variant] = match variant {
            SchemeVariant::Neutral => [12.0, 8.0, 16.0, 2.0, 2.0].map(key),
            SchemeVariant::Vibrant => {
                let (second, third) = match source.hue {
                    // Material does not turn the hue of black.
                    0.0 => (0.0, 0.0),
                    ..41.0 => (18.0, 35.0),
                    ..61.0 => (15.0, 30.0),
                    ..101.0 => (10.0, 20.0),
                    ..131.0 => (12.0, 25.0),
                    ..181.0 => (15.0, 30.0),
                    ..251.0 => (18.0, 35.0),
                    ..301.0 => (15.0, 30.0),
                    _ => (12.0, 25.0),
                };
                [
                    key(200.0),
                    turned_key(second, 24.0),
                    turned_key(third, 32.0),
                    key(10.0),
                    key(12.0),
                ]
            }
            SchemeVariant::Complementary => harmony(150.0, 210.0),
            SchemeVariant::Triadic => harmony(120.0, 240.0),
            SchemeVariant::Analogous => harmony(45.0, -45.0),
        };
        Self {
            primary,
            secondary,
            tertiary,
            neutral,
            neutral_variant,
            error: Hct::key_color(25.0, 84.0),
        }
    }

    /// The color that a palette is made from.
    pub const fn of(&self, palette: PaletteName) -> Hct {
        match palette {
            PaletteName::Primary => self.primary,
            PaletteName::Secondary => self.secondary,
            PaletteName::Tertiary => self.tertiary,
            PaletteName::Neutral => self.neutral,
            PaletteName::NeutralVariant => self.neutral_variant,
        }
    }

    /// The colors of a role in light and in dark mode.
    pub fn light_and_dark(&self, role: SemanticRole) -> [Color; 2] {
        let (key_color, light, dark) = match role {
            SemanticRole::Primary => (self.primary, 40.0, 80.0),
            SemanticRole::OnPrimary => (self.primary, 100.0, 20.0),
            SemanticRole::PrimaryContainer => (self.primary, 90.0, 30.0),
            SemanticRole::OnPrimaryContainer => (self.primary, 10.0, 90.0),
            SemanticRole::Secondary => (self.secondary, 40.0, 80.0),
            SemanticRole::OnSecondary => (self.secondary, 100.0, 20.0),
            SemanticRole::SecondaryContainer => (self.secondary, 90.0, 30.0),
            SemanticRole::OnSecondaryContainer => (self.secondary, 10.0, 90.0),
            SemanticRole::Tertiary => (self.tertiary, 40.0, 80.0),
            SemanticRole::OnTertiary => (self.tertiary, 100.0, 20.0),
            SemanticRole::TertiaryContainer => (self.tertiary, 90.0, 30.0),
            SemanticRole::OnTertiaryContainer => (self.tertiary, 10.0, 90.0),
            SemanticRole::Background | SemanticRole::Surface => (self.neutral, 98.0, 6.0),
            SemanticRole::OnBackground | SemanticRole::OnSurface => (self.neutral, 10.0, 90.0),
            SemanticRole::SurfaceVariant => (self.neutral_variant, 90.0, 30.0),
            SemanticRole::OnSurfaceVariant => (self.neutral_variant, 30.0, 80.0),
            SemanticRole::Outline => (self.neutral_variant, 50.0, 60.0),
            SemanticRole::OutlineVariant => (self.neutral_variant, 80.0, 30.0),
            SemanticRole::InverseSurface => (self.neutral, 20.0, 90.0),
            SemanticRole::InverseOnSurface => (self.neutral, 95.0, 20.0),
            SemanticRole::Error => (self.error, 40.0, 80.0),
            SemanticRole::OnError => (self.error, 100.0, 20.0),
            SemanticRole::ErrorContainer => (self.error, 90.0, 30.0),
            SemanticRole::OnErrorContainer => (self.error, 10.0, 90.0),
        };
        [light, dark].map(|tone| Color::from(Hct { tone, ..key_color }))
    }
}
