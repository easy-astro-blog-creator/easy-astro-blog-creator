//! easy-abc - Pages
//! ================
//!
//! One module for each kind of page.

mod about;
mod carousel;
mod document;
mod post;
mod post_list;
mod problems;
mod simple;

use std::sync::Arc;

use dioxus::prelude::*;
use easy_abc_content::{Collection, Hero, ImageSize, Post, PreviewSize, Problems, Site, Slug};

use self::{
    about::About,
    carousel::Carousel,
    post::PostPage,
    post_list::PostList,
    simple::{NotFound, ReadMe, ThemePage},
};
use crate::{
    components::*,
    route::Route,
    theme_lab::{ThemeLab, ThemeLabProps},
};

pub use self::{
    document::{Document, DocumentProps},
    problems::{ProblemPage, ProblemPageProps},
};
