//! easy-abc - Navigation
//! =====================
//!
//! A bar at the left edge that opens under the mouse, or a bar at the bottom of a phone.

use super::*;

#[component]
pub fn Navbar() -> Element {
    let site = use_context::<Arc<Site>>();
    rsx! {
        nav {
            id: "navbar-desktop",
            class: "background-gradient hidden text-semantic-on-surface-variant md:block",
            "aria-label": "Main",
            div { class: "navbar-fun-line" }
            Icon { class: "nav-arrow", shape: IconShape::NavArrow }
            ul { class: "grid h-full w-full grid-rows-[repeat(20,_minmax(0,_1fr))] items-center justify-around",
                li { class: "nav-item row-start-2 row-end-4",
                    NavLink { to: Route::PostList, "Blog" }
                    span { class: "nav-sub-text italic", {site.config.site_description.clone()} }
                }
                li { class: "nav-item row-start-5 row-end-6",
                    NavLink { to: Route::About, "About" }
                }
                li { class: "nav-item row-start-[12] row-end-[18]", SocialMenu {} }
                li { class: "nav-item nav-sub-text row-start-[18] row-end-[21] block!", Footer {} }
            }
        }
        nav {
            id: "navbar-mobile",
            class: "background-gradient fixed bottom-0 left-0 flex h-[9svh] w-full text-semantic-on-surface-variant md:hidden",
            "aria-label": "Main",
            ul { class: "grid h-full w-full grid-cols-3 grid-rows-1 items-stretch justify-items-stretch py-1",
                li { class: "mobile-navbar-icon col-start-1 col-end-2 flex flex-col items-center justify-center",
                    SocialMenu {}
                }
                li { class: "mobile-navbar-icon col-start-2 col-end-3 flex flex-col items-center justify-center",
                    ShareButton { class: "flex h-full w-full flex-col justify-center", icon_class: "self-center" }
                }
                li { class: "dropdown z-[999] col-start-3 col-end-4 flex h-full w-full items-center justify-center",
                    ul { class: "dropdown-content nav-content-mobile z-[999]", tabindex: "0",
                        li { NavLink { to: Route::About, "About" } }
                        li { class: "mx-6 flex flex-col",
                            NavLink { to: Route::PostList, "Blog" }
                        }
                    }
                    div {
                        class: "nav-arrow-wrapper mobile-navbar-icon",
                        role: "button",
                        tabindex: "0",
                        "aria-label": "Menu",
                        div { class: "navbar-fun-line" }
                        Icon { class: "nav-arrow rotate-180", shape: IconShape::NavArrow }
                    }
                }
            }
        }
    }
}

/// Underlined on its own page and on every page below it.
#[component]
fn NavLink(to: Route, children: Element) -> Element {
    let route = use_context::<Route>();
    let current = if route == to {
        Some("page")
    } else if to != Route::About && route.path().starts_with(&to.path()) {
        Some("true")
    } else {
        None
    };
    rsx! {
        a { class: "nav-link", href: to.path(), "aria-current": current, {children} }
    }
}
