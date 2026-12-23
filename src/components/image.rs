//! easy-abc - Pictures
//! ===================
//!
//! The size of a picture is part of the page, so nothing moves when it arrives.

use super::*;

#[component]
pub fn PostImage(
    image: ImageAsset,
    alt: Option<String>,
    #[props(default)] class: &'static str,
) -> Element {
    let size = image.size;
    rsx! {
        img {
            class,
            src: image.url,
            alt: alt.unwrap_or_default(),
            width: size.map(|size| size.width.to_string()),
            height: size.map(|size| size.height.to_string()),
            loading: "lazy",
            decoding: "async",
        }
    }
}
