//! easy-abc-content - Markdown
//! ===========================
//!
//! Turns the Markdown of a post into HTML. The `markdown` crate does most of it. Added are
//! typographic punctuation, colors for code, the picture files next to a post and links to its
//! headings.

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "the parser knows many kinds of nodes, and each step cares about a few of them"
)]
#![expect(
    clippy::arithmetic_side_effects,
    clippy::string_slice,
    reason = "the parser and the patterns only report places that are in the text"
)]

mod github_dark;
mod highlight;
mod images;
mod plain_text;
mod punctuation;
mod renderer;
mod source;

use std::{ops::Range, panic};

use ::markdown::{
    CompileOptions, Options, ParseOptions,
    mdast::{Image, ImageReference, InlineCode, Link, Node, ReferenceKind, Text},
    unist::Position,
};
use syntect::{
    easy::HighlightLines,
    highlighting::{
        Color, FontStyle, ScopeSelectors, StyleModifier, Theme, ThemeItem, ThemeSettings,
    },
    html::{IncludeBackground, append_highlighted_html_for_styled_line},
    parsing::{SyntaxReference, SyntaxSet},
    util::LinesWithEndings,
};

use super::*;

use self::{
    github_dark::GithubDark, highlight::CodeHighlighter, images::PostImages,
    punctuation::Punctuation, source::MarkdownSource,
};

pub use self::{
    plain_text::PlainText,
    renderer::{MarkdownErr, MarkdownRenderer, RenderedMarkdown},
};
