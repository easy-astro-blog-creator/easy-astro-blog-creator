//! colorfun - Themes
//! =================
//!
//! All colors of a website, for light and for dark mode, and the CSS that sets them.

use super::*;

/// The two choices that all colors of a website are generated from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub primary: Color,
    pub variant: SchemeVariant,
}

impl Theme {
    /// Sets one property for each color, such as `--colors-semantic-primary:47.93% 0.11465 242.43;`.
    #[must_use]
    pub fn to_css(self) -> String {
        let key_colors = KeyColors::new(self);
        let semantic = |mode: fn([Color; 2]) -> Color| {
            let declarations = SemanticRole::ALL.map(|role| {
                let color = mode(key_colors.light_and_dark(role)).to_oklch();
                format!("--colors-semantic-{}:{color};", role.name())
            });
            declarations.concat()
        };
        let palettes = PaletteName::ALL.map(|name| {
            let palette = TonalPalette::new(key_colors.of(name).into());
            let declarations = PaletteStep::ALL.map(|step| {
                let color = palette.color(step).to_oklch();
                format!("--colors-{}-{}:{color};", name.name(), step.name())
            });
            declarations.concat()
        });

        let light = semantic(|[light, _]| light) + &palettes.concat();
        let dark = semantic(|[_, dark]| dark);
        // Pages are printed in light colors. Without JavaScript nothing can switch to the dark ones, so the
        // system's setting decides.
        format!(
            ":root{{{light}}}@media screen{{:root.dark{{{dark}}}}}\
             @media screen and (scripting:none) and (prefers-color-scheme:dark){{:root{{{dark}}}}}"
        )
    }
}

/// What a color is used for. `OnPrimary` is for text on a `Primary` background, and so on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SemanticRole {
    Primary,
    OnPrimary,
    PrimaryContainer,
    OnPrimaryContainer,
    Secondary,
    OnSecondary,
    SecondaryContainer,
    OnSecondaryContainer,
    Tertiary,
    OnTertiary,
    TertiaryContainer,
    OnTertiaryContainer,
    Background,
    OnBackground,
    Surface,
    OnSurface,
    SurfaceVariant,
    OnSurfaceVariant,
    Outline,
    OutlineVariant,
    InverseSurface,
    InverseOnSurface,
    Error,
    OnError,
    ErrorContainer,
    OnErrorContainer,
}

impl SemanticRole {
    pub const ALL: [Self; 26] = [
        Self::Primary,
        Self::OnPrimary,
        Self::PrimaryContainer,
        Self::OnPrimaryContainer,
        Self::Secondary,
        Self::OnSecondary,
        Self::SecondaryContainer,
        Self::OnSecondaryContainer,
        Self::Tertiary,
        Self::OnTertiary,
        Self::TertiaryContainer,
        Self::OnTertiaryContainer,
        Self::Background,
        Self::OnBackground,
        Self::Surface,
        Self::OnSurface,
        Self::SurfaceVariant,
        Self::OnSurfaceVariant,
        Self::Outline,
        Self::OutlineVariant,
        Self::InverseSurface,
        Self::InverseOnSurface,
        Self::Error,
        Self::OnError,
        Self::ErrorContainer,
        Self::OnErrorContainer,
    ];

    /// `on-primary`, as in `--colors-semantic-on-primary`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::OnPrimary => "on-primary",
            Self::PrimaryContainer => "primary-container",
            Self::OnPrimaryContainer => "on-primary-container",
            Self::Secondary => "secondary",
            Self::OnSecondary => "on-secondary",
            Self::SecondaryContainer => "secondary-container",
            Self::OnSecondaryContainer => "on-secondary-container",
            Self::Tertiary => "tertiary",
            Self::OnTertiary => "on-tertiary",
            Self::TertiaryContainer => "tertiary-container",
            Self::OnTertiaryContainer => "on-tertiary-container",
            Self::Background => "background",
            Self::OnBackground => "on-background",
            Self::Surface => "surface",
            Self::OnSurface => "on-surface",
            Self::SurfaceVariant => "surface-variant",
            Self::OnSurfaceVariant => "on-surface-variant",
            Self::Outline => "outline",
            Self::OutlineVariant => "outline-variant",
            Self::InverseSurface => "inverse-surface",
            Self::InverseOnSurface => "inverse-on-surface",
            Self::Error => "error",
            Self::OnError => "on-error",
            Self::ErrorContainer => "error-container",
            Self::OnErrorContainer => "on-error-container",
        }
    }
}

/// The palettes of a theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaletteName {
    Primary,
    Secondary,
    Tertiary,
    Neutral,
    NeutralVariant,
}

impl PaletteName {
    pub const ALL: [Self; 5] = [
        Self::Primary,
        Self::Secondary,
        Self::Tertiary,
        Self::Neutral,
        Self::NeutralVariant,
    ];

    /// `neutral-variant`, as in `--colors-neutral-variant-950`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Secondary => "secondary",
            Self::Tertiary => "tertiary",
            Self::Neutral => "neutral",
            Self::NeutralVariant => "neutral-variant",
        }
    }
}
