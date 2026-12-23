//! easy-abc - Document
//! ===================
//!
//! A complete page: head, navigation and what belongs to its route.

use super::*;

#[component]
pub fn Document(site: Arc<Site>, route: Route, assets: PageAssets) -> Element {
    use_context_provider(|| site);
    use_context_provider(|| route.clone());
    rsx! {
        Head { assets }
        body {
            header {
                Navbar {}
                ThemeToggle {}
                ShareButton {
                    class: "share-button-desktop flex flex-col justify-center bg-semantic-surface-variant/30 sm:hidden md:bottom-[3svh] md:min-h-[5svw] md:w-[5svw] lg:min-h-[4svw] lg:w-[4svw]",
                    icon_class: "h-auto w-7/12 self-center pb-1 text-semantic-on-surface-variant",
                }
            }
            main {
                match route {
                    Route::About => rsx! { About {} },
                    Route::PostList(collection) => rsx! { PostList { collection } },
                    Route::Post(collection, slug) => rsx! { PostPage { collection, slug } },
                    Route::EasyAbout | Route::EasyReadMe => rsx! { ReadMe {} },
                    Route::Theme => rsx! { ThemePage {} },
                    Route::NotFound => rsx! { NotFound {} },
                }
                div { class: "mt-auto mb-0 md:hidden", Footer {} }
            }
            script { dangerous_inner_html: include_str!("../scripts/page.js") }
        }
    }
}
