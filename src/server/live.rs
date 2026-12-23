//! easy-abc - Live reload
//! ======================
//!
//! Brings the author's changes to pages that are already open.

use super::*;

/// Tells open pages to load again.
#[derive(Debug, Clone, Default)]
pub struct LiveReload(watch::Sender<()>);

impl LiveReload {
    pub const PATH: &str = "/_reload";

    /// Added to every page. It also loads the page again when this program has been rebuilt.
    pub const SCRIPT: &str = concat!(
        "<script>",
        include_str!("../scripts/live_reload.js"),
        "</script>"
    );

    pub fn notify(&self) {
        self.0.send_replace(());
    }

    /// Sends an event with every change.
    pub fn events(&self) -> Response {
        let changes = stream::unfold(self.0.subscribe(), async |mut changes| {
            changes.changed().await.ok()?;
            Some((
                Ok::<_, Infallible>(Event::default().data("changed")),
                changes,
            ))
        });
        Sse::new(changes)
            .keep_alive(KeepAlive::default())
            .into_response()
    }
}

/// Edits of page markup that `dx serve` reports instead of rebuilding this program.
#[derive(Debug, Default)]
pub struct RsxChanges(Mutex<Vec<HotReloadMsg>>);

impl RsxChanges {
    pub fn add(&self, change: HotReloadMsg) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(change);
    }

    pub fn apply_to(&self, dom: &mut VirtualDom) {
        let changes = self
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        // Changed markup can show a component for the first time, which then needs its own changes.
        for _ in 0..2 {
            for change in &changes {
                if let Err(err) = dioxus_devtools::try_apply_changes(dom, change) {
                    eprintln!("this change shows up after the next rebuild: {err:?}");
                }
            }
            dom.render_immediate(&mut NoOpMutations);
        }
    }
}
