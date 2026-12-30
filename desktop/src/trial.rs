//! Lets a test run a script in the page and hear what it gave. No app that a person gets has this.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, fs, thread};

use tauri::webview::PageLoadEvent;
use tauri::{App, Manager, Url, WebviewWindowBuilder, Wry};

static BEGUN: AtomicBool = AtomicBool::new(false);

/// Changes something on the computer, so a test can see whether somebody reached it.
#[tauri::command]
pub fn touch() -> Result<(), String> {
    let mark = env::var("FACTKEEP_TRIAL_MARK").map_err(|error| error.to_string())?;
    fs::write(mark, "touched").map_err(|error| error.to_string())
}

/// Whether the script runs in the shell's own page.
pub fn stays_at_home() -> bool {
    env::var_os("FACTKEEP_TRIAL_OWN").is_some()
}

/// Writes an address down in place of opening it.
pub fn noted(to: &Url) -> bool {
    let Some(path) = env::var_os("FACTKEEP_TRIAL_OUTSIDE") else { return false };
    let file = fs::OpenOptions::new().append(true).create(true).open(path);
    file.and_then(|mut file| writeln!(file, "{to}")).is_ok()
}

/// Leaves the keyboard to the person at the computer.
pub fn behind(app: &mut App) {
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}

pub fn prepare(window: WebviewWindowBuilder<'_, Wry, App>) -> WebviewWindowBuilder<'_, Wry, App> {
    // The window stays in front, because a hidden one draws nothing.
    window.always_on_top(true).focused(false).on_page_load(|window, page| {
        let wanted = if stays_at_home() { "tauri" } else { "http" };
        let Ok(script) = env::var("FACTKEEP_TRIAL_SCRIPT").and_then(|path| fs::read_to_string(path).map_err(|_| env::VarError::NotPresent)) else { return };
        if page.event() != PageLoadEvent::Finished || page.url().scheme() != wanted || BEGUN.swap(true, Ordering::SeqCst) {
            return;
        }
        let begun = window.eval(format!(
            "window.trialTold = undefined; (async () => {{ {script}\n }})().then(said => {{ window.trialTold = String(said) }}, why => {{ window.trialTold = 'FAILED ' + why }})"
        ));
        if let Err(error) = begun {
            eprintln!("the script did not begin: {error}");
        }
        thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(50));
            let app = window.app_handle().clone();
            let asked = window.eval_with_callback("window.trialTold", move |said| {
                // It comes as JSON: a text once there is one, and else nothing.
                let Ok(told) = serde_json::from_str::<String>(&said) else { return };
                if let Some(path) = env::var_os("FACTKEEP_TRIAL_TOLD") {
                    let _ = fs::write(path, told);
                }
                app.exit(0);
            });
            if asked.is_err() {
                return;
            }
        });
    })
}
