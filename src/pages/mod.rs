//! easy-abc - Pages
//! ================
//!
//! One module for each kind of page.

mod about;
mod carousel;
mod document;
mod not_found;
mod post;
mod post_list;
mod problems;

use std::sync::Arc;

use dioxus::prelude::*;
use easy_abc_content::{Hero, ImageSize, Post, PreviewSize, Problems, Site, Slug};

use self::{
    about::About, carousel::Carousel, not_found::NotFound, post::PostPage, post_list::PostList,
};
use crate::{components::*, route::Route};

pub use self::{
    document::{Document, DocumentProps},
    problems::{ProblemPage, ProblemPageProps},
};
