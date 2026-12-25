//! A small web app on the person's own computer, over any store. They see what agents made, follow any number to
//! its source, comment, and approve or refuse.
//!
//! Everything in the store may have been written by a hostile agent, so the app treats all of it as text.

mod act;
mod change;
mod desk;
mod files;
mod seal;
mod server;
mod view;

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use factkeep_contract::Store;
use tiny_http::Server;

use desk::{Desk, Refusal};
use seal::Seal;
pub use seal::SealError;
use server::Door;

/// How many requests are answered at once. One person's page asks for a few.
const THREADS: usize = 4;

/// How to start the app.
#[derive(Clone, Debug)]
pub struct Options {
    /// Where to listen on this computer. 0 takes any free port, but then the address of a work changes each time.
    pub port: u16,
    /// The person's name, shown beside what they write.
    pub by: String,
    /// The file with the key that seals decisions. It is made if it does not exist. Keep it outside the store.
    pub seal_key: PathBuf,
    /// The folder of large files, each named by its SHA-256, if there is one.
    pub files: Option<PathBuf>,
}

/// Why the app did not start.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The address is taken or not allowed.
    #[error("cannot listen on 127.0.0.1:{0}: {1}. Close the program that uses it, or choose another port")]
    Listen(u16, String),
    /// The key file cannot be used.
    #[error(transparent)]
    Seal(#[from] SealError),
    /// The system gave no random bytes.
    #[error("the system gave no random bytes for the secret: {0}")]
    Random(std::io::Error),
}

/// The running app. It stops when this is dropped.
pub struct App {
    link: String,
    server: Arc<Server>,
    threads: Vec<JoinHandle<()>>,
}

impl App {
    /// The link to open. It holds this start's secret, so give it only to the person.
    pub fn link(&self) -> &str {
        &self.link
    }

    /// Goes on until the program is stopped.
    pub fn wait(mut self) {
        for thread in self.threads.drain(..) {
            // A thread that failed has said so itself.
            let _ = thread.join();
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        // Each call wakes one waiting thread, which then ends.
        for _ in &self.threads {
            self.server.unblock();
        }
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// Starts the app on this computer only, and returns at once.
pub fn start<S: Store + 'static>(store: Arc<S>, options: Options) -> Result<App, StartError> {
    let Options { port, by, seal_key, files } = options;
    let seal = Seal::open(&seal_key)?;
    let secret = seal::secret().map_err(StartError::Random)?;
    let listen = |problem: String| StartError::Listen(port, problem);
    let server = Server::http((Ipv4Addr::LOCALHOST, port)).map_err(|error| listen(error.to_string()))?;
    let address = server.server_addr().to_ip().ok_or_else(|| listen("it has no address".into()))?.to_string();
    let link = format!("http://{address}/#open={secret}");
    let (server, door) = (Arc::new(server), Arc::new(Door { address, secret }));
    let desk = Arc::new(Desk { store, seal, by, files, tickets: Mutex::default() });
    let threads = (0..THREADS).map(|_| {
        let (server, door, desk) = (Arc::clone(&server), Arc::clone(&door), Arc::clone(&desk));
        std::thread::spawn(move || server::serve(&server, &door, &desk))
    });
    Ok(App { link, threads: threads.collect(), server })
}
