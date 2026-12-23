//! easy-abc - Browser program
//! ==========================
//!
//! Replaces the static theme lab with a live one. The page already shows the same markup, so readers only
//! notice that it starts to react.

use colorfun::Theme;
use dioxus::prelude::*;

use crate::theme_lab::{ThemeLab, ThemeLabProps};

pub struct Client;

impl Client {
    pub fn start() {
        let Some(container) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(ThemeLabProps::CONTAINER_ID))
        else {
            return;
        };
        let attribute = |name| container.get_attribute(name).unwrap_or_default();
        let (Ok(primary), Ok(variant)) = (
            attribute("data-primary").parse(),
            attribute("data-variant").parse(),
        ) else {
            return;
        };
        container.set_inner_html("");
        dioxus::web::launch::launch_virtual_dom(
            VirtualDom::new_with_props(
                ThemeLab,
                ThemeLabProps {
                    initial: Theme { primary, variant },
                    random: Some(web_sys::js_sys::Math::random()),
                },
            ),
            dioxus::web::Config::new().rootelement(container),
        );
    }
}
