//! Running: the lock, the connections, and a stop that loses nothing.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use factkeep_app::Error;
use hyper::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::{Service, service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::GracefulShutdown;
use hyper_util::service::TowerToHyperService;
use tokio::net::TcpListener;
use tokio::sync::{Semaphore, watch};

use crate::door::Door;
use crate::join::Joins;
use crate::keys::random;
use crate::line::Line;
use crate::load::{Loads, Searches};
use crate::news::line::Lines;
use crate::page::Sessions;
use crate::space::{Link, take_out};
use crate::{Folder, Server, routes};

/// How many connections are open at once. When all places are taken, a new one takes that of the oldest without a key.
const CONNECTIONS: usize = 4_096;
/// Each connection is one open file, and can read or write another.
const FILES_EACH: u64 = 2;
/// Files that the server needs besides its connections: three for each store.
const SPARE_FILES: u64 = 256;
/// How long a new client may take to say what it wants.
const FIRST: Duration = Duration::from_secs(5);
/// The same for each request after the first, and how long a quiet connection stays open.
const HEADERS: Duration = Duration::from_secs(10);
/// The most bytes that the headers of a request may have.
const MOST_HEADERS: usize = 64 * 1024;
/// How long requests that still run may take after the signal to stop.
const GRACE: Duration = Duration::from_secs(30);
/// How many threads wait for the disk. One workspace never uses more than [`Turns`](crate::load) has.
const THREADS: usize = 512;

/// How to run.
#[derive(Clone, Debug)]
pub struct Options {
    /// Where to listen. Port 0 takes any that is free.
    pub listen: SocketAddr,
    /// A proxy in front does TLS, so other computers may reach this one.
    pub behind_tls_proxy: bool,
    /// The most bytes that a file may have.
    pub most_file: u64,
    /// Print a link with which one person makes the first space.
    pub begin: bool,
    /// Switch scripts of HTML pages and views off for every space.
    pub no_scripts: bool,
    /// Spaces where scripts of HTML pages and views are switched off.
    pub no_scripts_in: Vec<String>,
}

/// Runs until a signal to stop comes. It says where it listens, and then one line for each request, on standard error.
pub fn run(folder: Folder, options: Options) -> Result<(), Error> {
    if !options.listen.ip().is_loopback() && !options.behind_tls_proxy {
        return Err(Error::Invalid(format!(
            "other computers could reach {}, and keys would cross the network in the open: listen on 127.0.0.1, \
             or put a proxy with TLS in front and say --behind-tls-proxy",
            options.listen
        )));
    }
    let mut lock = folder.lock()?;
    let failed = |error: std::io::Error| Error::Invalid(format!("the server cannot run: {error}"));
    let runtime =
        tokio::runtime::Builder::new_multi_thread().enable_all().max_blocking_threads(THREADS).build();
    let runtime = runtime.map_err(failed)?;
    let listener = runtime.block_on(bind(options.listen))?;
    let address = listener.local_addr().unwrap_or(options.listen);
    lock.tell(address).map_err(failed)?;
    let code = if options.begin { Some(random()?) } else { None };
    let link = code.as_deref().map(|code| Link::new(code, (folder.clock())())).transpose()?;
    let vault = crate::access::open_vault(folder.path(), folder.clock().clone());
    let server = Arc::new(Server {
        folder,
        open: Mutex::default(),
        loads: Loads::default(),
        searches: Searches::default(),
        lines: Lines::default(),
        run: random()?[..12].to_owned(),
        works: crate::work::Works::default(),
        desks: crate::desktop::Desks::default(),
        sessions: Sessions::new(options.behind_tls_proxy, address.port()),
        joins: Joins::new(),
        returns: crate::returning::Returns::default(),
        link: link.unwrap_or_default(),
        secure: options.behind_tls_proxy,
        most_file: options.most_file,
        scripts: crate::Scripts {
            all: options.no_scripts,
            spaces: options.no_scripts_in.into_iter().collect(),
        },
        bridges: crate::frame::Bridges::default(),
        addresses: Arc::new(crate::bytes::Addresses::new(options.most_file)),
        mcp: Default::default(),
        stop: watch::Sender::new(false),
        vault,
    });
    let done = runtime.block_on(listen(server, listener, address, code.as_deref()));
    // A write that nobody waits for any more is still finished.
    runtime.shutdown_timeout(GRACE);
    done
}

async fn bind(address: SocketAddr) -> Result<TcpListener, Error> {
    TcpListener::bind(address).await.map_err(|error| {
        Error::Invalid(format!(
            "the server cannot listen on {address}: {error}: choose another with --listen"
        ))
    })
}

async fn listen(
    server: Arc<Server>,
    listener: TcpListener,
    address: SocketAddr,
    code: Option<&str>,
) -> Result<(), Error> {
    let mut end = std::pin::pin!(signal()?);
    eprintln!("factkeep: listening on http://{address}");
    if let Some(code) = code {
        let place =
            if server.secure { "https://YOUR.ADDRESS".to_owned() } else { format!("http://{address}") };
        eprintln!(
            "factkeep: open this link to make your first space. It works once, for 10 minutes:\n\n  \
             {place}/begin#{code}\n"
        );
    }

    let app = routes::router(&server);
    let most = connections();
    eprintln!("factkeep: up to {most} clients at once");
    let places = Arc::new(Semaphore::new(most));
    let door = Arc::new(Door::default());
    let open = GracefulShutdown::new();
    loop {
        let stream = tokio::select! {
            () = &mut end => break,
            stream = listener.accept() => stream,
        };
        let stream = match stream {
            Ok((stream, _)) => stream,
            Err(error) => {
                // One client may have left. If there are no more files to open, waiting helps.
                eprintln!("factkeep: a connection could not be taken: {error}");
                tokio::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
        };
        if places.available_permits() == 0 {
            door.make_room();
        }
        let place = tokio::select! {
            () = &mut end => break,
            place = Arc::clone(&places).acquire_owned() => place,
        };
        let guest = door.enter();
        // Answers are small and someone waits for them.
        let _ = stream.set_nodelay(true);
        let (service, here) = (TowerToHyperService::new(app.clone()), guest.clone());
        let service = service_fn(move |mut request: Request<Incoming>| {
            here.has_asked();
            take_out(&mut request);
            request.extensions_mut().insert(here.clone());
            service.call(request)
        });
        let connection = http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(HEADERS)
            .max_buf_size(MOST_HEADERS)
            .serve_connection(TokioIo::new(Line::new(stream)), service);
        let connection = open.watch(connection);
        tokio::spawn(async move {
            let _place = place;
            let silent = async {
                if tokio::time::timeout(FIRST, guest.asks()).await.is_ok() {
                    std::future::pending::<()>().await;
                }
            };
            tokio::select! {
                // It ends in many harmless ways, and each request has its own line in the log.
                _ = connection => {}
                () = silent => {}
                () = guest.must_leave() => {}
            }
            guest.is_gone();
        });
    }

    eprintln!("factkeep: stopping");
    drop(listener);
    server.stop.send_replace(true);
    if tokio::time::timeout(GRACE, open.shutdown()).await.is_err() {
        eprintln!("factkeep: some requests took too long and were cut off");
    }
    Ok(())
}

/// As many as the system lets us open, with some files to spare.
fn connections() -> usize {
    #[cfg(unix)]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let wanted = CONNECTIONS as u64 * FILES_EACH + SPARE_FILES;
        let now = getrlimit(Resource::Nofile);
        if now.current.is_some_and(|files| files < wanted) {
            let more = Some(now.maximum.map_or(wanted, |most| most.min(wanted)));
            let _ = setrlimit(Resource::Nofile, Rlimit { current: more, maximum: now.maximum });
        }
        let files = getrlimit(Resource::Nofile).current.unwrap_or(wanted);
        let left = usize::try_from(files.saturating_sub(SPARE_FILES) / FILES_EACH).unwrap_or(CONNECTIONS);
        left.clamp(16, CONNECTIONS)
    }
    #[cfg(not(unix))]
    CONNECTIONS
}

/// Ends when someone presses Ctrl-C or the system says stop. On Windows another program can only send Ctrl-Break.
fn signal() -> Result<impl Future<Output = ()>, Error> {
    let failed = |error: std::io::Error| Error::Invalid(format!("the server cannot hear a stop: {error}"));
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut stop = signal(SignalKind::terminate()).map_err(failed)?;
        let mut key = signal(SignalKind::interrupt()).map_err(failed)?;
        Ok(async move {
            tokio::select! { _ = stop.recv() => {}, _ = key.recv() => {} }
        })
    }
    #[cfg(windows)]
    {
        use tokio::signal::windows::{ctrl_break, ctrl_c};
        let mut stop = ctrl_break().map_err(failed)?;
        let mut key = ctrl_c().map_err(failed)?;
        Ok(async move {
            tokio::select! { _ = stop.recv() => {}, _ = key.recv() => {} }
        })
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = failed;
        Ok(async { drop(tokio::signal::ctrl_c().await) })
    }
}
