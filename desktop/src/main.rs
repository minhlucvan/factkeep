//! The trial of a window for Factkeep: see `knowledge/changes/open-in-a-window`. It starts the `factkeep` that is packed
//! beside it, signs its window in, and shows the pages of that server as a browser does.

mod server;
#[cfg(feature = "trial")]
mod trial;

use std::error::Error;
use std::path::PathBuf;
use std::sync::Mutex;
use std::{env, thread};

use tauri::webview::{Cookie, NewWindowResponse};
use tauri::{App, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder};

use server::Server;

/// The server that this app started. It is taken out once, when the app ends.
struct Running(Mutex<Option<Server>>);

fn main() {
    let app = tauri::Builder::default();
    #[cfg(feature = "trial")]
    let app = app.invoke_handler(tauri::generate_handler![trial::touch]);
    let app = app.setup(open).build(tauri::generate_context!()).unwrap_or_else(|error| {
        eprintln!("Factkeep did not start: {error}");
        std::process::exit(1);
    });
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            let running = app.state::<Running>();
            let server = running.0.lock().ok().and_then(|mut server| server.take());
            drop(server);
        }
    });
}

fn open(app: &mut App) -> Result<(), Box<dyn Error>> {
    let data = match env::var_os("FACTKEEP_DESKTOP_DATA") {
        Some(chosen) => PathBuf::from(chosen),
        None => app.path().app_data_dir()?,
    };
    let program = env::current_exe()?.with_file_name("factkeep");
    let server = Server::start(&program, &data)?;
    let cookie = Cookie::parse(server.sign_in()?)?.into_owned();
    let home = Url::parse(&server.address())?;
    app.manage(Running(Mutex::new(Some(server))));

    #[cfg(feature = "trial")]
    trial::behind(app);
    let origin = home.origin();
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Factkeep")
        .inner_size(1200.0, 900.0)
        .on_navigation(move |to| {
            // The first page is the shell's own, and is there before the server answers.
            let stays = to.origin() == origin || to.scheme() == "tauri" || to.as_str() == "about:blank";
            if !stays {
                outside(to);
            }
            stays
        })
        .on_new_window(|to, _| {
            outside(&to);
            NewWindowResponse::Deny
        });
    #[cfg(feature = "trial")]
    let window = trial::prepare(window);
    let window = window.build()?;

    // Not on the thread that draws, because the engine needs that one to take the cookie.
    thread::spawn(move || {
        let done = window.set_cookie(cookie).and_then(|()| {
            #[cfg(feature = "trial")]
            if trial::stays_at_home() {
                return Ok(());
            }
            window.navigate(home)
        });
        if let Err(error) = done {
            eprintln!("Factkeep could not show its pages: {error}");
        }
    });
    Ok(())
}

/// Opens an address in the browser of the system, if it is one for a browser.
fn outside(to: &Url) {
    if !["http", "https", "mailto"].contains(&to.scheme()) {
        return;
    }
    #[cfg(feature = "trial")]
    if trial::noted(to) {
        return;
    }
    if let Err(error) = std::process::Command::new("/usr/bin/open").arg(to.as_str()).spawn() {
        eprintln!("{to} could not be opened: {error}");
    }
}
