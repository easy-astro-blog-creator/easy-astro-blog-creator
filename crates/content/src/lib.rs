//! easy-abc-content - The content of a blog
//! ========================================
//!
//! Reads the settings, posts and images of a blog and turns them into everything that its pages
//! need. [`Site::load`] returns a complete site or every problem at once, so that one broken post
//! never hides another.

#[macro_use]
mod pattern;

mod config;
mod date;
mod feed;
mod front_matter;
mod git;
mod image;
mod markdown;
mod post;
mod post_colors;
mod post_file;
mod problem;
mod root;
mod site;
mod slug;
mod social;

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
    fmt::{self, Write as _},
    fs,
    io::{self, Cursor},
    num::NonZeroU32,
    path::{self, Path, PathBuf},
    process::Command,
    str::FromStr,
    sync::LazyLock,
};

use ::image::{
    DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, RgbaImage,
    codecs::webp::WebPDecoder, metadata::Orientation,
};
use colorfun::{Color, DistinctColors, SchemeVariant, Theme};
use jiff::{ZonedDateTime, civil::Date};
use moxcms::{ColorProfile, Layout, TransformOptions};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use regex::{Captures, Regex};
use serde::{Deserialize, Deserializer, de};
use serde_saphyr::UserMessageFormatter;
use sha2::{Digest, Sha256};

use self::{git::GitDates, post::PostLoader};

pub use self::{
    config::SiteConfig,
    date::{PostDate, PostDateErr},
    feed::{RssFeed, Sitemap},
    front_matter::{FrontMatter, FrontMatterErr, PostSource},
    image::{ImageAsset, ImageErr, ImageSize},
    markdown::{MarkdownErr, MarkdownRenderer, PlainText, RenderedMarkdown},
    post::{Collection, Hero, Post, PreviewSize},
    post_colors::PostColors,
    post_file::PostFile,
    problem::{Problem, Problems},
    root::{SiteRoot, SiteRootErr},
    site::{EasySection, Site},
    slug::{HeadingSlugger, Slug},
    social::{SocialLink, SocialPlatform},
};
