//! easy-abc-content - Plain text
//! =============================
//!
//! Reduces Markdown to its words, for previews and for the time that it takes to read them.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlainText(String);

impl PlainText {
    /// The text for previews, without code, tables and HTML.
    #[must_use]
    pub fn for_preview(markdown: &str) -> Self {
        let mut text = String::new();
        // A post that cannot be read is reported when it is rendered.
        if let Ok(source) = MarkdownSource::read(markdown) {
            Self::push_words(&source.tree, &mut text);
        }
        let text = regex!(PostImages::SETTINGS).replace_all(&text, "");
        Self(text.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `5 min read`, estimated from every word of the post including code. Empty without words.
    #[must_use]
    pub fn reading_time(markdown: &str) -> String {
        const WORDS_PER_MINUTE: usize = 200;
        let text = MarkdownSource::read(markdown).map(|source| source.tree.to_string());
        let words = text.unwrap_or_default().split_whitespace().count();
        match words.div_ceil(WORDS_PER_MINUTE) {
            0 => String::new(),
            minutes => format!("{minutes} min read"),
        }
    }

    fn push_words(node: &Node, text: &mut String) {
        match node {
            Node::Text(Text { value, .. })
            | Node::InlineCode(InlineCode { value, .. })
            | Node::Image(Image { alt: value, .. })
            | Node::ImageReference(ImageReference { alt: value, .. }) => text.push_str(value),
            Node::Break(_) => text.push(' '),
            Node::Table(_) | Node::FootnoteDefinition(_) => {}
            _ => {
                for child in node.children().into_iter().flatten() {
                    Self::push_words(child, text);
                }
                if matches!(node, Node::Paragraph(_) | Node::Heading(_)) {
                    text.push(' ');
                }
            }
        }
    }
}
