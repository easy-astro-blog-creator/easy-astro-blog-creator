//! colorfun - Test of the themes
//! =============================
//!
//! Websites keep their colors, and Tailwind knows all of them.

use colorfun::{Color, PaletteName, PaletteStep, SchemeVariant, SemanticRole, Theme};

#[test]
fn themes_have_the_original_colors() {
    let primary = Color([64, 161, 230]);
    let themes = SchemeVariant::ALL.map(|variant| Theme { primary, variant }.to_css());
    let expected: Vec<&str> = include_str!("themes.txt").lines().collect();
    assert_eq!(themes.as_slice(), expected);
}

#[test]
fn tailwind_has_every_color() {
    let semantic = SemanticRole::ALL.map(|role| format!("semantic-{}", role.name()));
    let shades = PaletteName::ALL
        .into_iter()
        .flat_map(|name| PaletteStep::ALL.map(|step| format!("{}-{}", name.name(), step.name())));
    for name in semantic.into_iter().chain(shades) {
        let line = format!("  --color-{name}: oklch(var(--colors-{name}));");
        let mut lines = include_str!("../tailwind.css").lines();
        assert!(lines.any(|other| other == line), "{line}");
    }
}
