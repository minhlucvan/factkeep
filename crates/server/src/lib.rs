//! One server for many teams: facts, files and tasks over HTTP, for whoever has a key.
//!
//! [`caller`] finds out who asks, [`workspace`] gives them a store that checks what they may write, and [`routes`],
//! [`mcp`] and [`web`] are the three ways in. A way in that is added there cannot forget these checks.

mod access;
mod acting;
mod api;
mod app;
pub mod app_keys;
mod asking;
mod body;
mod bytes;
mod caller;
mod collection;
mod comparing;
mod day;
mod desktop;
mod door;
mod editor;
mod faces;
mod favourites;
mod files;
mod folder;
mod frame;
mod graph;
mod heard;
mod holds;
mod in_step;
mod index;
mod inside;
mod join;
mod kept;
mod keys;
mod kinds;
mod line;
mod listing;
mod load;
mod log;
mod login;
mod map;
mod mcp;
mod members;
mod news;
pub mod offered;
mod own;
mod page;
mod places;
mod properties;
mod protocol;
mod refused;
mod returning;
mod router;
mod routes;
mod seed;
mod serve;
mod sheet;
mod space;
mod start;
mod texts;
mod today;
mod tools;
mod trash;
mod trust;
mod values;
mod web;
mod window;
mod work;
mod workspace;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use factkeep_contract::Clock;
use tokio::sync::watch;

use crate::bytes::Addresses;
use crate::join::Joins;
use crate::load::{Loads, Searches};
use crate::news::line::Lines;
use crate::page::Sessions;
use crate::refused::Refused;
use crate::returning::Returns;
use crate::space::Link;
use crate::work::Works;
use crate::workspace::Workspace;

pub use factkeep_team::shapes::Role;
pub use folder::Folder;
pub use keys::{KeyLine, Keys};
pub use serve::{Options, run};

/// Where a workspace is once it is open.
type Place = Mutex<Option<Arc<Workspace>>>;

/// What every request shares.
pub(crate) struct Server {
    folder: Folder,
    /// Opened when the first request for one comes, and kept.
    open: Mutex<HashMap<String, Arc<Place>>>,
    loads: Loads,
    /// How many lines for news are open.
    lines: Lines,
    /// A word that is another one after each start. See [`news`].
    run: String,
    searches: Searches,
    sessions: Sessions,
    joins: Joins,
    /// The words for windows that take the place of others.
    returns: Returns,
    /// How the first space is made. Without it nobody can make one here.
    link: Link,
    /// A proxy in front does TLS.
    secure: bool,
    mcp: mcp::Slot,
    /// The most bytes that a file may have.
    most_file: u64,
    /// Whether scripts are switched off, for all spaces or for some.
    scripts: Scripts,
    /// The frames that are open, by the random secret in their address.
    bridges: frame::Bridges,
    /// Where the bytes of one file can come in once.
    addresses: Arc<Addresses>,
    /// What agents with a harness do right now.
    works: Works,
    /// The fixed requests that the desktop app of this server carries out, and where it was seen.
    desks: crate::desktop::Desks,
    /// Turns to `true` when the server shall stop.
    stop: watch::Sender<bool>,
    /// The sealed vault of this server folder.
    vault: access::Vault,
}

impl Server {
    pub(crate) fn clock(&self) -> &Clock {
        self.folder.clock()
    }

    /// The folder of this server, for Access and its files.
    pub(crate) fn folder(&self) -> &Folder {
        &self.folder
    }

    /// The sealed vault of this server folder.
    pub(crate) fn vault(&self) -> &access::Vault {
        &self.vault
    }

    /// Whether a proxy in front does TLS, which decides the address of the router and the cookie.
    pub(crate) fn secure(&self) -> bool {
        self.secure
    }

    /// Whether whoever runs the server switched scripts off for this space.
    fn scripts_off(&self, workspace: &str) -> bool {
        self.scripts.off(workspace)
    }

    /// Does work that may wait for the disk, on a thread that may wait. It is finished even if the client leaves.
    async fn blocking<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Self) -> Result<T, Refused> + Send + 'static,
    ) -> Result<T, Refused> {
        let server = Arc::clone(self);
        let done = tokio::task::spawn_blocking(move || work(&server)).await;
        done.unwrap_or_else(|crash| Err(Refused::broken(&format!("a request crashed: {crash}"))))
    }

    async fn still_good(self: &Arc<Self>, id: String) -> Result<Option<KeyLine>, Refused> {
        self.blocking(move |server| Ok(server.folder.keys().still_good(&id)?)).await
    }

    /// The workspace of a key. The name must come from the key, never from a request.
    pub(crate) fn workspace(&self, name: &str) -> Result<Arc<Workspace>, Refused> {
        // Opening one can take long, so nobody waits for it but those who want the same one.
        let place = {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(open.entry(name.into()).or_default())
        };
        let mut place = place.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(workspace) = &*place {
            return Ok(Arc::clone(workspace));
        }
        let workspace = Workspace::open(
            &self.folder.workspace(name),
            &space::place(name),
            self.clock(),
            self.folder.keys(),
        )?;
        let workspace = Arc::new(workspace);
        kept::name_pages(self.folder.keys(), name, &*workspace.store)?;
        *place = Some(Arc::clone(&workspace));
        Ok(workspace)
    }
}

/// Which spaces have scripts switched off by whoever runs the server.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scripts {
    all: bool,
    spaces: std::collections::BTreeSet<String>,
}

impl Scripts {
    pub(crate) fn off(&self, workspace: &str) -> bool {
        self.all || self.spaces.contains(workspace)
    }
}
