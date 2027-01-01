//! Factkeep in a window of its own: see `knowledge/changes/open-in-a-window`. It starts the `factkeep` that is packed
//! beside it, signs its window in, and shows the pages of that server as a browser does. No page may call it.

mod bar;
mod errand;
mod line;
mod mac;
mod news;
mod server;
#[cfg(feature = "trial")]
mod trial;
mod update;
mod window;

use std::error::Error;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use std::{env, fs, process, thread};

use tauri::{App, AppHandle, Manager, RunEvent};

use line::Line;
use server::{Server, Trouble};

pub type Done<T> = Result<T, Box<dyn Error>>;

/// How often to look whether the server still runs.
const LOOK: Duration = Duration::from_millis(500);
/// A server that ends so often within a minute has a fault that another start does not mend.
const OFTEN: usize = 3;

/// What the parts of the shell share.
pub struct Shell {
    program: PathBuf,
    data: PathBuf,
    server: Mutex<Option<Server>>,
    /// The shell's own way to the server, once there is a space.
    pub line: Line,
    is_ending: AtomicBool,
    /// Only one update check or download runs at a time.
    pub updates: update::Gate,
    /// While this file is locked, a second start of the app shows the first one.
    only: File,
}

impl Shell {
    fn server(&self) -> MutexGuard<'_, Option<Server>> {
        self.server.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The port of the server, while there is one.
    pub fn port(&self) -> Option<u16> {
        self.server().as_ref().map(|server| server.port)
    }

    /// A code that signs somebody in once. Without a space there is nobody.
    pub fn code(&self) -> Done<String> {
        server::code(&self.program, &self.data)
    }

    /// From now on nobody is asked, and no server is started again.
    pub fn ends(&self) {
        self.is_ending.store(true, Ordering::SeqCst);
    }

    pub fn data(&self) -> &std::path::Path {
        &self.data
    }

    /// Lets a restarted app take the lock that keeps one copy running.
    pub fn hand_over(&self) {
        if let Err(error) = self.only.unlock() {
            eprintln!("Factkeep could not let go of its start lock: {error}");
        }
    }
}

fn main() {
    let app = tauri::Builder::default()
        .menu(bar::menu)
        .on_menu_event(|app, event| bar::chosen(app, event.id().as_ref()));
    #[cfg(feature = "trial")]
    let app = app.invoke_handler(tauri::generate_handler![trial::touch]);
    let app = app.setup(open).build(tauri::generate_context!()).unwrap_or_else(|error| {
        eprintln!("Factkeep did not start: {error}");
        process::exit(1);
    });
    app.run(|app, event| match event {
        RunEvent::Reopen { .. } => window::show(app),
        RunEvent::Exit => end(app),
        _ => {}
    });
}

fn open(app: &mut App) -> Done<()> {
    let data = app.path().app_data_dir()?;
    #[cfg(feature = "trial")]
    let data = env::var_os("FACTKEEP_DESKTOP_DATA").map_or(data, PathBuf::from);
    fs::create_dir_all(&data)?;
    let only = OpenOptions::new().create(true).truncate(false).write(true).open(data.join("app.lock"))?;
    if only.try_lock().is_err() {
        // The system brings the one that runs to the front.
        let _ = process::Command::new("/usr/bin/open").args(["-b", &app.config().identifier]).status();
        process::exit(0);
    }
    // A new version removes the old bundle that an update kept, and the rest of the update files.
    update::after_start(&data, &update::running_version());
    let program = env::current_exe()?.with_file_name("factkeep");
    // A new space begins without a page of setup: the app gives it its first name. It can be renamed in Settings.
    let name = first_name();
    // Before the window opens, the server is ready and a new app's local space is made. Then the window's own first
    // page is Home, and the sign-in goes out before the web view finishes loading its empty shell page. A cookie set
    // after that load may be left out of the first navigation, which would show the sign-in page.
    let started = prepare_server(&program, &data, &name).ok().flatten();
    let has_server = started.is_some();
    app.manage(Shell {
        program,
        data,
        server: Mutex::new(started),
        line: Line::default(),
        is_ending: AtomicBool::new(false),
        updates: update::Gate::default(),
        only,
    });
    #[cfg(feature = "trial")]
    trial::behind(app);
    window::open(app.handle())?;
    if has_server {
        // Right away, on this thread, while the window still loads its own empty page.
        window::enter(app.handle())?;
    }
    let handle = app.handle().clone();
    thread::spawn(move || update::start(&handle));
    let handle = app.handle().clone();
    // Not on the thread that draws: the engine needs that one to take the cookie.
    thread::spawn(move || watch(&handle, name));
    let handle = app.handle().clone();
    thread::spawn(move || news::listen(&handle));
    // The fixed requests of the page's server: start a built-in agent's runner, or open a program with a prompt.
    let handle = app.handle().clone();
    thread::spawn(move || errand::watch(&handle));
    Ok(())
}

/// Starts the server before the window opens, and makes a new app's first space. The person and the title come from the
/// app, so no page of setup stands in the way. If anything goes wrong, the watcher starts again and says why.
fn prepare_server(program: &Path, data: &Path, name: &str) -> Result<Option<Server>, Trouble> {
    let (server, first) = Server::start(program, data)?;
    if let Some(link) = first {
        let port = server.port;
        // A system name that the server cannot take falls back to a simple one, and the space still opens.
        if line::make_first_space(port, &link, name, "My space").is_err() {
            line::make_first_space(port, &link, "You", "My space").map_err(Trouble::from)?;
        }
    }
    Ok(Some(server))
}

/// Starts the server, shows it, and starts it again if it ends by a fault.
fn watch(app: &AppHandle, name: String) {
    let shell = app.state::<Shell>();
    let mut starts: Vec<Instant> = Vec::new();
    while !shell.is_ending.load(Ordering::SeqCst) {
        let runs = shell.server().as_mut().is_some_and(|server| !server.is_gone());
        if runs {
            thread::sleep(LOOK);
            continue;
        }
        drop(shell.server().take());
        starts.retain(|at| at.elapsed() < Duration::from_secs(60));
        let begun = if starts.len() < OFTEN {
            starts.push(Instant::now());
            Server::start(&shell.program, &shell.data)
        } else {
            Err(Trouble::ended(&shell.data))
        };
        let shown = begun.and_then(|(server, first)| {
            *shell.server() = Some(server);
            // A quit that came meanwhile found no server to stop.
            if shell.is_ending.load(Ordering::SeqCst) {
                drop(shell.server().take());
                return Ok(());
            }
            // The first start makes the local space itself. No folder, no form, no code on a page.
            if let Some(link) = first {
                let port = shell.port().ok_or_else(|| Trouble::new("The server has no port."))?;
                // A system name that the server cannot take falls back to a simple one, and the space still opens.
                if line::make_first_space(port, &link, &name, "My space").is_err() {
                    line::make_first_space(port, &link, "You", "My space")?;
                }
            }
            window::enter(app).map_err(Trouble::from)
        });
        if let Err(trouble) = shown {
            drop(shell.server().take());
            starts.clear();
            if !mac::ask(app, &trouble.title, &trouble.says, "Try Again", "Quit") {
                return app.exit(1);
            }
        }
    }
}

/// Quits, after a yes if an agent is at work.
pub fn quit(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let shell = app.state::<Shell>();
        if let Some(says) = at_work(&shell)
            && !mac::ask(&app, &says, STOPS, "Quit", "Cancel")
        {
            return;
        }
        shell.ends();
        app.exit(0);
    });
}

/// Restarts into an installed update, after a yes if an agent is at work. It stops the server as Quit does.
pub fn restart(app: &AppHandle) {
    let shell = app.state::<Shell>();
    if let Some(says) = at_work(&shell)
        && !mac::ask(app, &says, STOPS, "Restart Now", "Cancel")
    {
        return;
    }
    shell.ends();
    shell.hand_over();
    app.restart();
}

/// The name that a new local space gives its first person: the system's own when it has one, else `You`.
fn first_name() -> String {
    for flag in ["-F", "-un"] {
        let said = process::Command::new("id").arg(flag).output();
        if let Ok(said) = said {
            let name = String::from_utf8_lossy(&said.stdout).trim().to_owned();
            if !name.is_empty() {
                return name;
            }
        }
    }
    "You".into()
}

const STOPS: &str = "Quitting stops the server on this Mac. What an agent has not handed in goes on when you open Factkeep again.";

/// Who holds a task now, in words. Nobody is asked about a server that goes on anyway.
fn at_work(shell: &Shell) -> Option<String> {
    if !shell.server().as_ref()?.is_ours() {
        return None;
    }
    news::at_work(&shell.line, shell.port()?, || shell.code())
}

/// The app ends. The Dock and the system end it without asking [`quit`], and nothing can hold that up. So if an agent is
/// at work then, the server may go on alone, and the next start finds it.
fn end(app: &AppHandle) {
    let shell = app.state::<Shell>();
    window::keep_place(app);
    let is_asked = shell.is_ending.swap(true, Ordering::SeqCst);
    let says = if is_asked { None } else { at_work(&shell) };
    let Some(mut server) = shell.server().take() else { return };
    if server.is_left() {
        mac::say_here("A server goes on", server::UNSURE);
        return;
    }
    if let Some(says) = says
        && !mac::ask_here(
            &says,
            "The server on this Mac can go on without the app until you open it again.",
            "Stop It Too",
            "Let It Go On",
        )
    {
        server.leave();
    }
}
