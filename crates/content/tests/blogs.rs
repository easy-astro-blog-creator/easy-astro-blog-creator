//! easy-abc-content - Tests
//! ========================
//!
//! Loads the two small blogs next to this file: a complete one, and one whose author made mistakes.

#![expect(
    clippy::panic_in_result_fn,
    reason = "a test may use `?` and assertions"
)]

use std::{error::Error, path::Path};

use easy_abc_content::{ImageAsset, MarkdownRenderer, Post, PostSource, Site, SiteRoot};

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn a_complete_blog_is_loaded() -> TestResult {
    let root = SiteRoot::find(Path::new("tests/blogs/complete"))?;
    let site = Site::load(&root, &MarkdownRenderer::new())?;
    site.check_images(&root)?;

    let config = &site.config;
    assert_eq!(config.site_title, "Ann's Blog");
    assert_eq!(config.site_url, "https://ann-1.github.io");
    assert_eq!(config.headshot_alt, "A photo of Ann Gardener");
    let links: Vec<&str> = config.social_links.iter().map(|link| &*link.url).collect();
    let expected = [
        "https://example.com/ann",
        "https://github.com/Ann-1",
        "https://fosstodon.org/@ann",
        "https://wa.me/4915123456789",
    ];
    assert_eq!(links, expected);

    let paths: Vec<String> = site.posts.iter().map(Post::path).collect();
    assert_eq!(paths, ["/blog/garden/", "/blog/old/"]);
    let [garden, old] = site.posts.as_slice() else {
        return Err("there are two posts".into());
    };
    assert_eq!(garden.title, "It's growing");
    assert_eq!(garden.html, include_str!("blogs/garden.html"));
    assert_eq!(garden.color.to_string(), "#d93c1f");
    assert_ne!(old.color, garden.color);
    assert_ne!(old.color, config.theme.primary);
    assert_eq!(old.modified, None);

    let read_me = &site.easy.ok_or("the README is a page")?.read_me;
    assert!(read_me.contains("<details open>"), "{read_me}");
    assert!(read_me.contains(r#"<img src="/cat.png""#), "{read_me}");
    Ok(())
}

#[test]
fn mistakes_are_explained() -> TestResult {
    let root = SiteRoot::find(Path::new("tests/blogs/broken"))?;
    let Err(problems) = Site::load(&root, &MarkdownRenderer::new()) else {
        return Err("a blog with mistakes is not published".into());
    };
    let problems = problems.to_string();
    for problem in [
        "public/easyAbcUserConfig.toml: ",
        "unknown field `theme`",
        "trip.md: there is no image `./beach.png` in the folder `trip`",
        "trip.md: the address of an image has spaces, write it like `![A cat](<black cat.png>)`",
    ] {
        assert!(problems.contains(problem), "{problem}\n\n{problems}");
    }

    let cut_off = ImageAsset::find(&root.blog_dir().join("trip"), "black cat.png")?;
    assert!(cut_off.published().is_err());

    for (post, problem) in [
        ("Hello", "the file has to begin with a line `---`"),
        ("title: A\npubDate: soon", "`soon` is not a date"),
        (
            "title: A\npubDate: 2024-01-01\ncolor: #40a1e6",
            "`color: '#40a1e6'`",
        ),
        ("title: A\npubDate: 2024-01-01\nhero: a.png", "heroImage"),
    ] {
        let source = post.replacen("title", "---\ntitle", 1) + "\n---\n";
        let Err(err) = PostSource::parse(&source) else {
            return Err(source.into());
        };
        assert!(err.to_string().contains(problem), "{problem}\n\n{err}");
    }
    Ok(())
}
