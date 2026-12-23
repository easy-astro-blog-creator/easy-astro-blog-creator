//! easy-abc - Export
//! =================
//!
//! Writes the finished site.

use super::*;

/// The complete static site, ready to be written to `folder`.
pub struct Export<'a> {
    pub root: &'a SiteRoot,
    pub renderer: &'a Renderer,
    pub folder: &'a Path,
}

impl Export<'_> {
    /// Replaces the old site and returns the addresses of all pages.
    pub fn write(&self) -> Result<Vec<String>, ServerErr> {
        let site = &self.renderer.site;
        if self.folder.exists() {
            fs::remove_dir_all(self.folder).map_err(ServerErr::file(self.folder))?;
        }
        for file in Folder::published_files(self.root)? {
            self.copy_file(&file.url_path, &file.source)?;
        }
        let stylesheet = STYLESHEET.to_string();
        let source = Folder::built_by_dx()?.join(stylesheet.trim_start_matches('/'));
        self.copy_file(&stylesheet, &source)?;
        self.write_file(
            &self.renderer.theme_css_path,
            self.renderer.theme_css.as_bytes(),
        )?;

        let routes = Route::all(site);
        for route in routes.iter().chain([&Route::NotFound]) {
            self.write_file(&route.file(), self.renderer.page(route.clone()).as_bytes())?;
        }
        let paths: Vec<String> = routes.iter().map(Route::path).collect();
        self.write_file(RssFeed::PATH, RssFeed::xml(site).as_bytes())?;
        self.write_file(Sitemap::INDEX_PATH, Sitemap::index_xml(site).as_bytes())?;
        self.write_file(
            Sitemap::PAGES_PATH,
            Sitemap::pages_xml(site, &paths).as_bytes(),
        )?;

        site.images()
            .into_par_iter()
            .try_for_each(|(url, image)| self.write_file(url, &image.published()?))?;
        Ok(paths)
    }

    fn write_file(&self, url_path: &str, bytes: &[u8]) -> Result<(), ServerErr> {
        let path = self.create_parent(url_path)?;
        fs::write(&path, bytes).map_err(ServerErr::file(path))
    }

    fn copy_file(&self, url_path: &str, source: &Path) -> Result<(), ServerErr> {
        let path = self.create_parent(url_path)?;
        fs::copy(source, path)
            .map(drop)
            .map_err(ServerErr::file(source))
    }

    fn create_parent(&self, url_path: &str) -> Result<PathBuf, ServerErr> {
        let path = self.folder.join(url_path.trim_start_matches('/'));
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(ServerErr::file(parent))?;
        }
        Ok(path)
    }
}
