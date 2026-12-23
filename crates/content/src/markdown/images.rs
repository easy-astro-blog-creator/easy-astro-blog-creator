//! easy-abc-content - Pictures of a post
//! =====================================
//!
//! Finds the files and completes the tags that show them.

use super::*;

#[derive(Debug)]
pub struct PostImages<'a> {
    folder: &'a Path,
    assets: Vec<ImageAsset>,
    errors: Vec<ImageErr>,
}

impl<'a> PostImages<'a> {
    /// Attributes for the picture in front of them, as in `![A cat](cat.png)(class:'small')`. They
    /// are the blog's own addition to Markdown, first made with `remark-imgattr`.
    pub const SETTINGS: &str =
        r#"\((?:[\s,]*[A-Za-z][-\w]*\s*:\s*(?:['"‘’“”][^'"‘’“”]*['"‘’“”]|[0-9]+))+[\s,]*\)"#;

    pub const fn new(folder: &'a Path) -> Self {
        Self {
            folder,
            assets: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// An address with spaces is none for the parser, which leaves everything in the text.
    pub fn check_spaces(&mut self, markdown: &str) {
        let addresses =
            regex!(r"!\[[^\]]*\]\(((?:[^()\n]|\([^()\n]*\))* (?:[^()\n]|\([^()\n]*\))*)\)");
        for image in addresses.captures_iter(markdown) {
            let (_, [address]) = image.extract();
            if ImageAsset::file(self.folder, address).is_ok() {
                self.errors.push(ImageErr::Spaces(address.to_owned()));
            }
        }
    }

    /// Replaces the addresses of files by published ones and turns settings into attributes.
    /// Pictures on their own do not stay in a paragraph.
    pub fn complete(&mut self, html: &str) -> String {
        let tags = regex!(&format!(
            r#"(?s)<!--.*?-->|<img\s(?:[^>"']|"[^"]*"|'[^']*')*>(?:{})?"#,
            PostImages::SETTINGS
        ));
        let html = tags.replace_all(html, |tag: &Captures| match tag.get_match().as_str() {
            comment if comment.starts_with("<!--") => comment.to_owned(),
            tag => self.complete_tag(tag),
        });
        let paragraphs = regex!(r"<p>((?:\s*(?:<a [^>]*>)?\s*<img [^>]*>\s*(?:</a>)?)+\s*)</p>");
        paragraphs.replace_all(&html, "$1").into_owned()
    }

    fn complete_tag(&mut self, tag: &str) -> String {
        let attributes = regex!(
            r#"([A-Za-z][-\w]*)(?:\s*[=:]\s*(?:"([^"]*)"|'([^']*)'|[‘’“”]([^‘’“”]*)[‘’“”]|([^\s"'>),]+))|())"#
        );
        let mut attributes: Vec<(&str, String)> = attributes
            .captures_iter(tag.trim_start_matches("<img"))
            .map(|attribute| {
                let (_, [name, value]) = attribute.extract();
                (name, value.trim().replace('"', "&quot;"))
            })
            .collect();
        let has_size = attributes
            .iter()
            .any(|(name, _)| ["width", "height"].contains(name));
        if let Some((_, address)) = attributes.iter_mut().find(|(name, _)| *name == "src")
            && let Some(asset) = self.find(address)
        {
            address.clone_from(&asset.url);
            if let Some(ImageSize { width, height }) = asset.size.filter(|_| !has_size) {
                attributes.push(("width", width.to_string()));
                attributes.push(("height", height.to_string()));
            }
            attributes.push(("loading", "lazy".to_owned()));
            attributes.push(("decoding", "async".to_owned()));
        }
        let mut tag = String::from("<img");
        for (name, value) in attributes {
            let _ = write!(tag, r#" {name}="{value}""#);
        }
        tag + ">"
    }

    /// Returns `None` for an address on the web, and after a mistake.
    fn find(&mut self, address: &str) -> Option<&ImageAsset> {
        if address.starts_with(['/', '#'])
            || address.contains("://")
            || address.starts_with("data:")
        {
            return None;
        }
        match ImageAsset::find(self.folder, &Self::decode(address)) {
            Ok(asset) => {
                self.assets.push(asset);
                self.assets.last()
            }
            Err(err) => {
                self.errors.push(err);
                None
            }
        }
    }

    /// The name of the file `my cat.png` is written `my%20cat.png` in an address.
    fn decode(address: &str) -> String {
        let address = MarkdownRenderer::unescape(address);
        let escapes = regex!("(?:%[0-9A-Fa-f]{2})+");
        let name = escapes.replace_all(&address, |escapes: &Captures| {
            let digits = escapes.get_match().as_str().split('%').skip(1);
            let bytes: Vec<u8> = digits
                .filter_map(|digits| u8::from_str_radix(digits, 16).ok())
                .collect();
            String::from_utf8_lossy(&bytes).into_owned()
        });
        name.into_owned()
    }

    pub fn finish(self) -> Result<Vec<ImageAsset>, MarkdownErr> {
        if self.errors.is_empty() {
            Ok(self.assets)
        } else {
            Err(MarkdownErr::Images(self.errors))
        }
    }
}
