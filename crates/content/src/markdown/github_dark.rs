//! easy-abc-content - Colors of code
//! =================================
//!
//! The color theme GitHub Dark, see `NOTICE.md`.

use super::*;

pub struct GithubDark;

impl GithubDark {
    const FOREGROUND: Color = Self::rgb(0xe1_e4_e8);
    const BACKGROUND: Color = Self::rgb(0x24_29_2e);
    const GRAY: Color = Self::rgb(0x6a_73_7d);
    const BLUE: Color = Self::rgb(0x79_b8_ff);
    const LIGHT_BLUE: Color = Self::rgb(0x9e_cb_ff);
    const PALE_BLUE: Color = Self::rgb(0xdb_ed_ff);
    const GREEN: Color = Self::rgb(0x85_e8_9d);
    const ORANGE: Color = Self::rgb(0xff_ab_70);
    const PINK: Color = Self::rgb(0xfd_ae_b7);
    const PURPLE: Color = Self::rgb(0xb3_92_f0);
    const RED: Color = Self::rgb(0xf9_75_83);

    /// The names that parts of code have in the grammars of the original, by color.
    const COLORS: [(Color, &str); 10] = [
        (
            Self::FOREGROUND,
            "variable.parameter.function, storage.modifier.package, storage.modifier.import, \
             variable.other, markup.italic, markup.bold",
        ),
        (
            Self::GRAY,
            "comment, punctuation.definition.comment, string.comment",
        ),
        (
            Self::BLUE,
            "constant, entity.name.constant, variable.other.constant, variable.other.enummember, \
             variable.language, support, support.constant, support.variable, string variable, \
             meta.module-reference, markup.heading, markup.heading entity.name, \
             markup.inline.raw, meta.diff.header, meta.separator, meta.output",
        ),
        (Self::PURPLE, "entity, meta.diff.range"),
        (
            Self::GREEN,
            "entity.name.tag, markup.quote, markup.inserted, meta.diff.header.to-file, \
             punctuation.definition.inserted, string.regexp constant.character.escape",
        ),
        (Self::RED, "keyword, storage"),
        (
            Self::LIGHT_BLUE,
            "string, punctuation.definition.string, \
             string punctuation.section.embedded source",
        ),
        (
            Self::ORANGE,
            "variable, punctuation.definition.list.begin.markdown, markup.changed, \
             punctuation.definition.changed",
        ),
        (
            Self::PINK,
            "invalid.broken, invalid.deprecated, invalid.illegal, invalid.unimplemented, \
             message.error, markup.deleted, meta.diff.header.from-file, \
             punctuation.definition.deleted",
        ),
        (
            Self::PALE_BLUE,
            "source.regexp, string.regexp, string.regexp source.ruby.embedded, \
             constant.other.reference.link, string.other.link",
        ),
    ];

    /// Names that only the grammars used here have, with the colors that the original gave to
    /// the same parts of code.
    const OTHER_COLORS: [(Color, &str); 6] = [
        (
            Self::FOREGROUND,
            "entity.name.enum.tag-digest, entity.name.tag.toml, meta.diff entity.name, \
             meta.function variable.parameter, meta.qualified-name.python meta.generic-name, \
             source.java support, source.js support.type, source.makefile string, \
             source.ruby variable, source.rust variable, variable.declaration.go",
        ),
        (
            Self::BLUE,
            "markup.raw.inline, meta.binding variable.other, meta.mapping.key.json string, \
             meta.mapping.key.json punctuation.definition.string, \
             source.shell.bash variable.parameter.option",
        ),
        (
            Self::PURPLE,
            "entity.name.function variable.other, meta.annotation meta.generic-name.python, \
             meta.generic.rust, meta.path, source.cs support, source.cs variable, \
             source.go support, source.js support, source.kotlin support, source.rust support, \
             source.scala support, source.ts support.function, storage.type.go, \
             variable.function, variable.other.member.cs, variable.type",
        ),
        (
            Self::RED,
            "source.php punctuation.accessor, source.rust punctuation.accessor, \
             storage.type support, support.type.stdint, support.type.sys-types, \
             variable.annotation.java",
        ),
        (
            Self::LIGHT_BLUE,
            "comment.block.documentation.python, \
             comment.block.documentation.python punctuation.definition.comment, meta.string, \
             source.shell.bash meta.function-call.arguments",
        ),
        (
            Self::ORANGE,
            "entity.name.field, meta.parameters variable.parameter, \
             punctuation.definition.list_item, support.type.custom-property, \
             variable.other.sass, variable.parameter.function.js",
        ),
    ];

    const FONT_STYLES: [(FontStyle, &str); 3] = [
        (
            FontStyle::ITALIC,
            "invalid.broken, invalid.deprecated, invalid.illegal, invalid.unimplemented, \
             markup.italic",
        ),
        (
            FontStyle::BOLD,
            "markup.heading, markup.heading entity.name, markup.bold, meta.diff.range, \
             meta.separator, string.regexp constant.character.escape",
        ),
        (
            FontStyle::UNDERLINE,
            "markup.underline, constant.other.reference.link, string.other.link",
        ),
    ];

    pub fn theme() -> Theme {
        let colors = Self::COLORS.iter().chain(&Self::OTHER_COLORS);
        let colors = colors.map(|(color, names)| {
            let style = StyleModifier {
                foreground: Some(*color),
                ..StyleModifier::default()
            };
            (style, names)
        });
        let font_styles = Self::FONT_STYLES.iter().map(|(font_style, names)| {
            let style = StyleModifier {
                font_style: Some(*font_style),
                ..StyleModifier::default()
            };
            (style, names)
        });
        Theme {
            settings: ThemeSettings {
                foreground: Some(Self::FOREGROUND),
                background: Some(Self::BACKGROUND),
                ..ThemeSettings::default()
            },
            scopes: colors
                .chain(font_styles)
                .map(|(style, names)| ThemeItem {
                    scope: Self::selectors(names),
                    style,
                })
                .collect(),
            ..Theme::default()
        }
    }

    #[expect(
        clippy::expect_used,
        reason = "the names are constants and covered by the tests"
    )]
    fn selectors(names: &str) -> ScopeSelectors {
        ScopeSelectors::from_str(names).expect("valid names")
    }

    const fn rgb(value: u32) -> Color {
        let [_, r, g, b] = value.to_be_bytes();
        Color {
            r,
            g,
            b,
            a: u8::MAX,
        }
    }
}
