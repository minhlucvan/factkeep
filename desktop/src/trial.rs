//! Lets a test run a script in the page and hear what it gave. No app that a person gets has this.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{env, fs, thread};

use tauri::webview::PageLoadEvent;
use tauri::{App, AppHandle, Manager, Url, WebviewWindowBuilder, Wry};

static BEGUN: AtomicBool = AtomicBool::new(false);
static ENDED: AtomicBool = AtomicBool::new(false);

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

/// Leaves the keyboard to the person at the computer. A test that wants to look at the window with the system's own tools
/// sets `FACTKEEP_TRIAL_VISIBLE` to keep it in the list of apps.
pub fn behind(app: &mut App) {
    if env::var_os("FACTKEEP_TRIAL_VISIBLE").is_none() {
        app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    }
}

/// Whether a test drives the app, so that no question of the system may stand in its way.
pub fn is_on() -> bool {
    env::var_os("FACTKEEP_TRIAL_TOLD").is_some()
}

/// The feed address that a test gives in place of the release feed.
pub fn update_feed() -> Option<String> {
    env::var_os("FACTKEEP_TRIAL_UPDATE_FEED").map(|feed| feed.to_string_lossy().into_owned())
}

/// The public update key that a test trusts in place of the committed one.
pub fn update_key() -> Option<String> {
    env::var("FACTKEEP_TRIAL_UPDATE_KEY").ok().filter(|key| !key.trim().is_empty())
}

/// What a test answers to a question in place of a person, and writes the question down. The answers stand in a file, one
/// for each line: what the question begins with, `=`, and the button.
pub fn answer(asked: &str) -> Option<String> {
    if !is_on() {
        return None;
    }
    note("asked", asked);
    let answers = env::var("FACTKEEP_TRIAL_ANSWERS").unwrap_or_default();
    let found = answers.lines().filter_map(|line| line.split_once('=')).find(|(of, _)| asked.contains(of));
    Some(found.map(|(_, answer)| answer.to_owned()).unwrap_or_default())
}

/// Writes down what the app would do on this computer, in place of opening a program, bringing an app forward or
/// copying a prompt. A test that sets `FACTKEEP_TRIAL_OPEN` reads it.
pub fn opened(kind: &str, what: &str) -> bool {
    let Some(path) = env::var_os("FACTKEEP_TRIAL_OPEN") else { return false };
    let file = fs::OpenOptions::new().append(true).create(true).open(path);
    let _ = file.and_then(|mut file| writeln!(file, "{kind}: {what}"));
    true
}

/// The program that a test gives in place of the bundled `factkeep` for the one click.
pub fn runner_program() -> Option<std::path::PathBuf> {
    env::var_os("FACTKEEP_TRIAL_RUNNER").map(std::path::PathBuf::from)
}

/// Writes a notice down in place of showing it.
pub fn notice(title: &str, says: &str) -> bool {
    if is_on() {
        note("notice", &format!("{title}: {says}"));
    }
    is_on()
}

fn note(kind: &str, says: &str) {
    let Some(path) = env::var_os("FACTKEEP_TRIAL_TOLD") else { return };
    let path = std::path::PathBuf::from(path).with_file_name("notes");
    let file = fs::OpenOptions::new().append(true).create(true).open(path);
    let _ = file.and_then(|mut file| writeln!(file, "{kind}: {says}"));
}

/// What comes after the script: the app quits at once, or as with the menu, or its window closes and it stays.
fn end(app: &AppHandle) {
    match env::var("FACTKEEP_TRIAL_END").as_deref() {
        Ok("quit") => crate::quit(app),
        Ok("close") => {
            if let Some(window) = app.get_webview_window(crate::window::MAIN) {
                let _ = window.close();
            }
        }
        Ok("stay") => {}
        _ => {
            app.state::<crate::Shell>().ends();
            app.exit(0);
        }
    }
}

pub fn prepare(window: WebviewWindowBuilder<'_, Wry, AppHandle>) -> WebviewWindowBuilder<'_, Wry, AppHandle> {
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
                if ENDED.swap(true, Ordering::SeqCst) {
                    return;
                }
                if let Some(path) = env::var_os("FACTKEEP_TRIAL_TOLD") {
                    let _ = fs::write(path, told);
                }
                end(&app);
            });
            if asked.is_err() || ENDED.load(Ordering::SeqCst) {
                return;
            }
        });
    })
}
