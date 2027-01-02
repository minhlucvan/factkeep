//! The menu. What the pages do with keys stays theirs: here is only what a window of the system has.

use std::sync::atomic::{AtomicU32, Ordering};

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem as Own, Submenu};
use tauri::{AppHandle, Manager, Wry};

use crate::window;

/// How large the pages are drawn, in percent.
static SIZE: AtomicU32 = AtomicU32::new(100);

pub fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, says: &str, keys: &str| MenuItem::with_id(app, id, says, true, Some(keys));
    let line = || Own::separator(app);
    Menu::with_items(
        app,
        &[
            &Submenu::with_items(
                app,
                "Factkeep",
                true,
                &[
                    &Own::about(app, None, None)?,
                    &MenuItem::with_id(app, "check-updates", "Check for Updates…", true, None::<&str>)?,
                    &line()?,
                    &Own::hide(app, None)?,
                    &Own::hide_others(app, None)?,
                    &Own::show_all(app, None)?,
                    &line()?,
                    // The one of the system would quit without the question.
                    &item("quit", "Quit Factkeep", "Cmd+Q")?,
                ],
            )?,
            &Submenu::with_items(app, "File", true, &[&Own::close_window(app, None)?])?,
            &Submenu::with_items(
                app,
                "Edit",
                true,
                &[
                    &Own::undo(app, None)?,
                    &Own::redo(app, None)?,
                    &line()?,
                    &Own::cut(app, None)?,
                    &Own::copy(app, None)?,
                    &Own::paste(app, None)?,
                    &Own::select_all(app, None)?,
                ],
            )?,
            &Submenu::with_items(
                app,
                "View",
                true,
                &[
                    &item("back", "Back", "Cmd+[")?,
                    &item("forward", "Forward", "Cmd+]")?,
                    &item("reload", "Reload", "Cmd+R")?,
                    &line()?,
                    &item("larger", "Zoom In", "Cmd+=")?,
                    &item("smaller", "Zoom Out", "Cmd+-")?,
                    &item("actual", "Actual Size", "Cmd+0")?,
                    &line()?,
                    &Own::fullscreen(app, None)?,
                ],
            )?,
            &Submenu::with_items(
                app,
                "Window",
                true,
                &[&Own::minimize(app, None)?, &Own::maximize(app, None)?],
            )?,
        ],
    )
}

pub fn chosen(app: &AppHandle, id: &str) {
    if id == "quit" {
        return crate::quit(app);
    }
    if id == "check-updates" {
        return crate::update::check_now(app);
    }
    let Some(window) = app.get_webview_window(window::MAIN) else { return };
    let done = match id {
        "back" => window.eval("history.back()"),
        "forward" => window.eval("history.forward()"),
        "reload" => window.reload(),
        _ => {
            let size = SIZE.load(Ordering::Relaxed);
            let size = match id {
                "larger" => (size + 10).min(300),
                "smaller" => (size - 10).max(50),
                _ => 100,
            };
            SIZE.store(size, Ordering::Relaxed);
            window.set_zoom(f64::from(size) / 100.0)
        }
    };
    if let Err(error) = done {
        eprintln!("{id} did not work: {error}");
    }
}
