//! easy-abc - Server
//! =================
//!
//! Renders the site, serves it while the author is writing, and writes it to disk.

#![expect(
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "`cargo blog` shows this output to the author"
)]

mod client_build;
mod command;
mod dev;
mod error;
mod export;
mod folder;
mod http;
mod live;
mod render;

use std::{
    convert::Infallible,
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{Arc, Mutex, PoisonError, RwLock},
    thread,
    time::{Duration, SystemTime},
};

use axum::{
    Router,
    extract::Path as UrlPath,
    http::{StatusCode, header},
    response::{
        IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{MethodRouter, get},
};
use dioxus::{core::NoOpMutations, prelude::VirtualDom};
use dioxus_devtools::{DevserverMsg, HotReloadMsg};
use easy_abc_content::{
    ImageErr, MarkdownRenderer, Problems, RssFeed, Site, SiteRoot, SiteRootErr, Sitemap,
};
use futures_util::stream;
use rayon::prelude::*;
use tokio::{net::TcpListener, runtime::Runtime, sync::watch};

use self::{
    client_build::ClientBuild,
    dev::DevServer,
    error::ServerErr,
    export::Export,
    folder::{Folder, FolderFile},
    http::{LocalServer, MediaType},
    live::{LiveReload, RsxChanges},
    render::Renderer,
};
use crate::{
    STYLESHEET,
    components::PageAssets,
    pages::{Document, DocumentProps, ProblemPage, ProblemPageProps},
    route::Route,
};

pub use self::command::Command;
