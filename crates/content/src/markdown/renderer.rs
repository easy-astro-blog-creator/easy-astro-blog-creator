//! easy-abc-content - Rendering
//! ============================
//!
//! Every step from the Markdown of a post to its HTML.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum MarkdownErr {
    #[error("the Markdown cannot be read, look for a code block in a list that never ends")]
    Unreadable,
    #[error("{}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))]
    Images(Vec<ImageErr>),
}

#[derive(Debug)]
pub struct MarkdownRenderer {
    highlighter: CodeHighlighter,
}

impl Default for MarkdownRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl MarkdownRenderer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            highlighter: CodeHighlighter::new(),
        }
    }

    /// Relative addresses of pictures are looked up in `folder`.
    pub fn render(&self, markdown: &str, folder: &Path) -> Result<RenderedMarkdown, MarkdownErr> {
        let source = MarkdownSource::read(markdown)?;
        let mut images = PostImages::new(folder);
        images.check_spaces(&source.text);
        let options = Options {
            parse: ParseOptions::gfm(),
            compile: CompileOptions {
                allow_dangerous_html: true,
                allow_dangerous_protocol: true,
                ..CompileOptions::default()
            },
        };
        let html = ::markdown::to_html_with_options(&Punctuation::improve(source), &options)
            .map_err(|_| MarkdownErr::Unreadable)?;
        let html = self.highlighter.color(&html);
        let html = images.complete(&html);
        Ok(RenderedMarkdown {
            html: Self::link_headings(&html),
            images: images.finish()?,
        })
    }

    /// Gives every heading an `id`.
    fn link_headings(html: &str) -> String {
        let mut slugger = HeadingSlugger::default();
        let headings = regex!("(?s)<h([1-6])>(.*?)</h[1-6]>");
        let html = headings.replace_all(html, |heading: &Captures| {
            let (_, [level, content]) = heading.extract();
            let text = Self::unescape(&regex!("<[^>]*>").replace_all(content, ""));
            let id = slugger.unique(text.trim());
            format!(r#"<h{level} id="{id}">{content}</h{level}>"#)
        });
        html.into_owned()
    }

    /// The characters that HTML text stands for.
    #[must_use]
    pub fn unescape(html: &str) -> String {
        html.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderedMarkdown {
    pub html: String,
    /// The local images it shows, in order of appearance.
    pub images: Vec<ImageAsset>,
}
