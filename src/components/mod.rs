//! easy-abc - Components
//! =====================
//!
//! The parts that pages are made of.

mod footer;
mod head;
mod icon;
mod image;
mod navbar;
mod post_color;
mod post_date;
mod social;
mod toggles;

use std::sync::Arc;

use colorfun::{PaletteStep, TonalPalette};
use dioxus::prelude::*;
use easy_abc_content::{Collection, ImageAsset, Post, PostDate, PreviewSize, Site, SocialPlatform};

use crate::{STYLESHEET, route::Route};

pub use self::{
    footer::Footer,
    head::{Head, PageAssets},
    icon::{Icon, IconShape},
    image::PostImage,
    navbar::Navbar,
    post_color::PostColor,
    post_date::PostDay,
    social::{SocialIcons, SocialMenu},
    toggles::{ShareButton, ThemeToggle},
};
