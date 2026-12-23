//! easy-abc-content - Reading Markdown
//! ===================================
//!
//! Works around two mistakes of the parser.

use super::*;

pub struct MarkdownSource {
    pub text: String,
    /// Knows the places of its nodes in the text.
    pub tree: Node,
}

impl MarkdownSource {
    pub fn read(markdown: &str) -> Result<Self, MarkdownErr> {
        let mut text = markdown.replace("\r\n", "\n");
        let mut corrections = Vec::new();
        Self::find_corrections(&Self::parse(&text)?, &text, &mut corrections);
        for (place, added) in corrections.into_iter().rev() {
            text.insert(place, added);
        }
        let tree = Self::parse(&text)?;
        Ok(Self { text, tree })
    }

    fn parse(text: &str) -> Result<Node, MarkdownErr> {
        // The parser panics when a list starts right after a code block that never ends.
        let tree = panic::catch_unwind(|| ::markdown::to_mdast(text, &ParseOptions::gfm()));
        tree.ok()
            .and_then(Result::ok)
            .ok_or(MarkdownErr::Unreadable)
    }

    /// The parser drops the second `#` of `# #1 tip` unless it is escaped. It overlooks rows of
    /// tables that start with some characters unless there is a space in front of them.
    fn find_corrections(tree: &Node, text: &str, corrections: &mut Vec<(usize, char)>) {
        let mut is_below_table = false;
        for node in tree.children().into_iter().flatten() {
            let Some(Position { start, end }) = node.position() else {
                continue;
            };
            let source = &text[start.offset..end.offset];
            let (places, added) = match node {
                Node::Heading(_) => (regex!(r"^#+[ \t]+(#).*[^# \t]"), '\\'),
                Node::Paragraph(_)
                    if is_below_table
                        || regex!(r"(?m)^[ >]*[-:| ]*-\s*\|[-:| ]*$").is_match(source) =>
                {
                    (regex!(r"(?m)^[ >]*([#*_`~${ei])"), ' ')
                }
                _ => {
                    is_below_table = matches!(node, Node::Table(_));
                    Self::find_corrections(node, text, corrections);
                    continue;
                }
            };
            corrections.extend(
                places
                    .captures_iter(source)
                    .filter_map(|place| Some((start.offset + place.get(1)?.start(), added))),
            );
            is_below_table = false;
        }
    }
}
