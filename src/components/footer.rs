//! easy-abc - Footer
//! =================
//!
//! The lines below everything else.

use super::*;

#[component]
pub fn Footer() -> Element {
    let site = use_context::<Arc<Site>>();
    let year = PostDate::today().year();
    rsx! {
        aside { class: "footer",
            p { class: "pb-1",
                "Create your own GitHub Pages blog with "
                a { href: "https://github.com/easy-astro-blog-creator/easy-astro-blog-creator", "easy-astro-blog-creator" }
                "!"
            }
            hr { class: "my-1 w-3/12 border-semantic-on-surface-variant/10" }
            p { "© {year} {site.config.full_name}." }
        }
    }
}
