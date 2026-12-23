//! easy-abc-content - Punctuation
//! ==============================
//!
//! Typographic quotation marks, dashes and ellipses in place of what a keyboard offers, like in the
//! original blog.

use super::*;

pub struct Punctuation;

impl Punctuation {
    /// Changes the texts and leaves code, HTML and addresses alone.
    pub fn improve(MarkdownSource { mut text, tree }: MarkdownSource) -> String {
        let mut changes = Vec::new();
        Self::find_marks(&tree, &text, &mut changes);
        for (place, marks) in changes.into_iter().rev() {
            text.replace_range(place, &marks);
        }
        text
    }

    fn find_marks(node: &Node, source: &str, changes: &mut Vec<(Range<usize>, String)>) {
        match node {
            // The text of these is the address, or the name of one.
            Node::Link(Link {
                position: Some(position),
                ..
            }) if !source[position.start.offset..].starts_with('[') => {}
            Node::LinkReference(link) if link.reference_kind != ReferenceKind::Full => {}
            Node::Text(Text {
                position: Some(position),
                ..
            }) => {
                let text = position.start.offset..position.end.offset;
                let marks = regex!(r#"-+|\.{3,}|'[0-9]{2}s\b|["']+"#);
                changes.extend(marks.find_iter(&source[text.clone()]).map(|found| {
                    let place = text.start + found.start()..text.start + found.end();
                    let (before, after) = (&source[..place.start], &source[place.end..]);
                    (place, Self::typeset(before, found.as_str(), after))
                }));
            }
            _ => {
                for child in node.children().into_iter().flatten() {
                    Self::find_marks(child, source, changes);
                }
            }
        }
    }

    fn typeset(before: &str, marks: &str, after: &str) -> String {
        const EMPHASIS: [char; 3] = ['*', '_', '~'];
        match marks {
            _ if before.ends_with('\\') => return marks.to_owned(),
            "--" => return "—".to_owned(),
            dots if dots.starts_with('.') => return "…".to_owned(),
            decade if decade.ends_with('s') => return decade.replace('\'', "’"),
            others if others.starts_with('-') || others == "''" || others == "\"\"" => {
                return others.to_owned();
            }
            _ => {}
        }
        let before = before.trim_end_matches(EMPHASIS).chars().next_back();
        let after = after.trim_start_matches(EMPHASIS).chars().next();
        let is_opening = after.is_some_and(|after| !after.is_whitespace())
            && before.is_none_or(|before| before.is_whitespace() || "([{<>|/=:-—".contains(before));
        marks
            .chars()
            .map(|mark| match (mark, is_opening) {
                ('"', true) => '“',
                ('"', false) => '”',
                (_, true) => '‘',
                (_, false) => '’',
            })
            .collect()
    }
}
