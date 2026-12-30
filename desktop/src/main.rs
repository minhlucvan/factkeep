//! Factkeep in a window of its own: see `knowledge/changes/open-in-a-window`. It starts the `factkeep` that is packed
//! beside it, signs its window in, and shows the pages of that server as a browser does. No page may call it.

mod bar;
mod line;
mod mac;
mod news;
mod server;
#[cfg(feature = "trial")]
mod trial;
mod window;

use std::error::Error;
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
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
    /// While this file is locked, a second start of the app shows the first one.
    _only: File,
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
    let program = env::current_exe()?.with_file_name("factkeep");
    // Only a new space takes its name from the folder. Whoever chooses none writes the name on the page.
    let chosen = if server::has_space(&data) { None } else { mac::folder() };
    app.manage(Shell {
        program,
        data,
        server: Mutex::default(),
        line: Line::default(),
        is_ending: AtomicBool::new(false),
        _only: only,
    });
    #[cfg(feature = "trial")]
    trial::behind(app);
    window::open(app.handle())?;
    let handle = app.handle().clone();
    // Not on the thread that draws: the engine needs that one to take the cookie.
    thread::spawn(move || {
        watch(&handle, chosen.and_then(|folder| Some(folder.file_name()?.to_str()?.to_owned())))
    });
    let handle = app.handle().clone();
    thread::spawn(move || news::listen(&handle));
    Ok(())
}

/// Starts the server, shows it, and starts it again if it ends by a fault.
fn watch(app: &AppHandle, mut called: Option<String>) {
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
            window::enter(app, first.as_deref(), called.take().as_deref()).map_err(Trouble::from)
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
