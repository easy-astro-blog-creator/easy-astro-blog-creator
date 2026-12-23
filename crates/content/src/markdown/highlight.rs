//! easy-abc-content - Code
//! =======================
//!
//! Shows code in colors.

use super::*;

/// Loading the grammars is slow, so it happens once.
#[derive(Debug)]
pub struct CodeHighlighter {
    syntaxes: SyntaxSet,
    theme: Theme,
}

impl CodeHighlighter {
    /// Names of languages that the grammars do not know or use for something else.
    const ALIASES: [(&str, &str); 34] = [
        ("apache", "htaccess"),
        ("apacheconf", "htaccess"),
        ("batch", "bat"),
        ("cjs", "js"),
        ("console", "bash"),
        ("csharp", "cs"),
        ("docker", "dockerfile"),
        ("fs", "fsx"),
        ("fsharp", "fsx"),
        ("gdscript", "gd"),
        ("golang", "go"),
        ("json5", "json"),
        ("jsonc", "json"),
        ("jsonl", "json"),
        ("jsx", "tsx"),
        ("mdx", "md"),
        ("mjs", "js"),
        ("mysql", "sql"),
        ("objc", "m"),
        ("objective-cpp", "mm"),
        ("plsql", "sql"),
        ("postcss", "css"),
        ("postgres", "sql"),
        ("postgresql", "sql"),
        ("python3", "py"),
        ("scheme", "scm"),
        ("shell", "bash"),
        ("shellscript", "bash"),
        ("shellsession", "bash"),
        ("ssh-config", "ssh_config"),
        ("system-verilog", "sv"),
        ("terminal", "bash"),
        ("vimscript", "vim"),
        ("xsl", "xml"),
    ];

    pub fn new() -> Self {
        let syntaxes = two_face::syntax::extra_newlines();
        for (alias, name) in Self::ALIASES {
            debug_assert!(
                syntaxes.find_syntax_by_token(name).is_some(),
                "`{alias}` stands for `{name}`, which has a grammar"
            );
        }
        Self {
            syntaxes,
            theme: GithubDark::theme(),
        }
    }

    /// Adds colors to every block of code whose language is known.
    pub fn color(&self, html: &str) -> String {
        const STYLE: &str = "background-color:#24292e;color:#e1e4e8; overflow-x: auto; \
                             white-space: pre-wrap; word-wrap: break-word;";
        let blocks =
            regex!(r#"<pre><code(?: class="language-([^"]*)"|())>([^<]*?)\n?</code></pre>"#);
        let html = blocks.replace_all(html, |block: &Captures| {
            let (_, [language, code]) = block.extract();
            let colored = self.find_syntax(language).and_then(|syntax| {
                let code = MarkdownRenderer::unescape(code);
                // The grammar of Markdown does not know the settings at the top of a post.
                match PostSource::split(&code) {
                    Some((settings, body)) if syntax.name == "Markdown" => {
                        let settings = self.color_lines(settings, self.find_syntax("yaml")?)?;
                        let body = self.color_lines(body, syntax)?;
                        Some(format!("---\n{settings}\n---\n{body}"))
                    }
                    _ => self.color_lines(&code, syntax),
                }
            });
            let code = colored.as_deref().unwrap_or(code);
            format!(r#"<pre style="{STYLE}" tabindex="0"><code>{code}</code></pre>"#)
        });
        html.into_owned()
    }

    fn color_lines(&self, code: &str, syntax: &SyntaxReference) -> Option<String> {
        let mut highlighter = HighlightLines::new(syntax, &self.theme);
        let mut html = String::new();
        for line in LinesWithEndings::from(code) {
            let pieces = highlighter.highlight_line(line, &self.syntaxes).ok()?;
            let without = IncludeBackground::No;
            append_highlighted_html_for_styled_line(&pieces, without, &mut html).ok()?;
        }
        Some(html)
    }

    fn find_syntax(&self, language: &str) -> Option<&SyntaxReference> {
        let language = language.to_lowercase();
        let alias = Self::ALIASES.iter().find(|(name, _)| *name == language);
        let name = alias.map_or(language.as_str(), |(_, name)| name);
        self.syntaxes.find_syntax_by_token(name)
    }
}
