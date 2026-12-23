//! easy-abc - Live view
//! ====================
//!
//! Shows the site for `dx serve`, always as the author's files are now.

use super::*;

pub struct DevServer {
    loader: SiteLoader,
    live_reload: LiveReload,
    /// The site as it is on disk, or what is wrong with it.
    current: RwLock<Result<Arc<Renderer>, Problems>>,
}

impl DevServer {
    const POLL_INTERVAL: Duration = Duration::from_millis(400);

    pub fn serve() -> Result<(), ServerErr> {
        let loader = SiteLoader {
            root: SiteRoot::find(Path::new("."))?,
            client: ClientBuild::find()?,
            markdown: MarkdownRenderer::new(),
            rsx_changes: Arc::default(),
        };
        // Before the site is read, so that a change in the meantime is noticed.
        let seen = loader.fingerprint();
        let current = RwLock::new(loader.load());
        let server = Arc::new(Self {
            loader,
            live_reload: LiveReload::default(),
            current,
        });

        let watcher = server.clone();
        thread::spawn(move || watcher.reload_on_changes(seen));

        let connection = server.clone();
        dioxus_devtools::connect(move |message| {
            if let DevserverMsg::HotReload(change) = message {
                connection.loader.rsx_changes.add(change);
                connection.live_reload.notify();
            }
        });

        let live_reload = server.live_reload.clone();
        LocalServer::new(move |path| server.answer(path))
            .route(LiveReload::PATH, get(async move || live_reload.events()))
            .listen(&dioxus_cli_config::fullstack_address_or_localhost().to_string())
    }

    fn current(&self) -> Result<Arc<Renderer>, Problems> {
        self.current
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Looks at the author's files a few times a second. Unlike notifications from the operating
    /// system this also works in containers and on network drives.
    fn reload_on_changes(&self, mut seen: Fingerprint) {
        loop {
            thread::sleep(Self::POLL_INTERVAL);
            let now = self.loader.fingerprint();
            if now != seen {
                seen = now;
                let site = self.loader.load();
                *self.current.write().unwrap_or_else(PoisonError::into_inner) = site;
                self.live_reload.notify();
            }
        }
    }

    fn answer(&self, path: &str) -> Response {
        if let Some(file) = self.static_file(path) {
            return file;
        }
        let watched = |page: String| MediaType::HTML.respond(page + LiveReload::SCRIPT);
        let renderer = match self.current() {
            Ok(renderer) => renderer,
            Err(problems) => {
                let page = watched(Renderer::problem_page(&problems));
                return (StatusCode::INTERNAL_SERVER_ERROR, page).into_response();
            }
        };
        let site = &renderer.site;
        if path == renderer.assets.theme_css {
            return MediaType::CSS.respond(renderer.theme_css.clone());
        }
        if let Some(image) = site.images().get(path) {
            return MediaType::respond_with_file(&image.source);
        }
        match path {
            RssFeed::PATH => return MediaType::XML.respond(RssFeed::xml(site)),
            Sitemap::INDEX_PATH => return MediaType::XML.respond(Sitemap::index_xml(site)),
            Sitemap::PAGES_PATH => {
                let paths: Vec<String> = Route::all(site).iter().map(Route::path).collect();
                return MediaType::XML.respond(Sitemap::pages_xml(site, &paths));
            }
            _ => {}
        }
        let Some(route) = Route::find(site, path) else {
            let page = watched(renderer.page(Route::NotFound));
            return (StatusCode::NOT_FOUND, page).into_response();
        };
        watched(renderer.page(route))
    }

    /// Files are looked up among those that exist, so no address can reach outside these folders.
    fn static_file(&self, path: &str) -> Option<Response> {
        [
            Folder::published_files(&self.loader.root),
            Folder::all_files(&self.loader.client.folder),
        ]
        .into_iter()
        .flatten()
        .flatten()
        .find(|file| file.url_path == path && path != "/index.html")
        .map(|file| MediaType::respond_with_file(&file.source))
    }
}

type Fingerprint = ([Vec<FolderFile>; 2], Option<SystemTime>);

/// Everything it takes to read the site again.
struct SiteLoader {
    root: SiteRoot,
    client: ClientBuild,
    markdown: MarkdownRenderer,
    rsx_changes: Arc<RsxChanges>,
}

impl SiteLoader {
    /// All files of the author, and when they were changed.
    fn fingerprint(&self) -> Fingerprint {
        let folders = [self.root.public_dir(), self.root.path().join("src/content")];
        let files = folders.map(|folder| Folder::all_files(&folder).unwrap_or_default());
        let read_me = fs::metadata(self.root.read_me()).and_then(|file| file.modified());
        (files, read_me.ok())
    }

    fn load(&self) -> Result<Arc<Renderer>, Problems> {
        let site = Site::load(&self.root, &self.markdown)
            .inspect_err(|problems| println!("{problems}"))?;
        Ok(Arc::new(Renderer::new(
            Arc::new(site),
            &self.client,
            Some(self.rsx_changes.clone()),
        )))
    }
}
