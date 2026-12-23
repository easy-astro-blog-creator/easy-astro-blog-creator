//! easy-abc - Rendering
//! ====================
//!
//! Turns the pages of a site into HTML.

use super::*;

pub struct Renderer {
    pub site: Arc<Site>,
    /// The site's colors. They are a file of their own because they come from the settings.
    pub theme_css: String,
    pub assets: PageAssets,
    /// Set while the author is working on the site.
    changes: Option<Arc<RsxChanges>>,
}

impl Renderer {
    pub fn new(site: Arc<Site>, client: &ClientBuild, changes: Option<Arc<RsxChanges>>) -> Self {
        let theme_css = site.config.theme.to_css();
        let mut hasher = DefaultHasher::new();
        theme_css.hash(&mut hasher);
        let assets = PageAssets {
            theme_css: format!("/assets/theme-{:016x}.css", hasher.finish()),
            theme_lab_script: client.script.clone(),
        };
        Self {
            site,
            theme_css,
            assets,
            changes,
        }
    }

    pub fn page(&self, route: Route) -> String {
        debug_assert!(
            route == Route::NotFound || Route::all(&self.site).contains(&route),
            "a page is only made if the site has its content"
        );
        let props = DocumentProps {
            site: self.site.clone(),
            route,
            assets: self.assets.clone(),
        };
        let mut dom = VirtualDom::new_with_props(Document, props);
        dom.rebuild_in_place();
        if let Some(changes) = &self.changes {
            changes.apply_to(&mut dom);
        }
        Self::html(&dom)
    }

    /// Shown instead of every page while the author's files cannot be read.
    pub fn problem_page(problems: &Problems) -> String {
        let mut dom = VirtualDom::new_with_props(
            ProblemPage,
            ProblemPageProps {
                problems: problems.clone(),
            },
        );
        dom.rebuild_in_place();
        Self::html(&dom)
    }

    /// RSX has no `html` element, so the outermost tags are written here.
    fn html(dom: &VirtualDom) -> String {
        let content = dioxus::ssr::render(dom);
        format!("<!DOCTYPE html><html lang=\"en\">{content}</html>")
    }
}
