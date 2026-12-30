//! The window: it shows the pages of the own server and nothing else, and it keeps its place.

use std::path::{Path, PathBuf};
use std::{fs, thread};

use tauri::webview::{Cookie, DownloadEvent, NewWindowResponse};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use crate::{Done, Shell, line, mac};

pub const MAIN: &str = "main";

/// Whether an address is one of the own server.
fn is_own(to: &Url, port: Option<u16>) -> bool {
    to.scheme() == "http"
        && to.host_str() == Some("127.0.0.1")
        && port.is_some()
        && to.port_or_known_default() == port
}

/// Opens the window with the shell's own first page, which is there before the server answers.
pub fn open(app: &AppHandle) -> Done<()> {
    let port = |app: &AppHandle| app.state::<Shell>().port();
    let (goes, opens) = (app.clone(), app.clone());
    let window = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title("Factkeep")
        .inner_size(1200.0, 900.0)
        .min_inner_size(400.0, 300.0)
        .on_navigation(move |to| {
            if is_own(to, port(&goes)) {
                // The server forgot the login, and only the shell can make a new one.
                if to.path().ends_with("/sign-in") {
                    again(&goes);
                    return false;
                }
                return true;
            }
            let stays = to.scheme() == "tauri" || to.as_str() == "about:blank";
            if !stays {
                outside(to);
            }
            stays
        })
        .on_new_window(move |to, _| {
            if !is_own(&to, port(&opens)) {
                outside(&to);
            } else if to.path().ends_with("/sign-in") {
                again(&opens);
            } else if let Some(window) = opens.get_webview_window(MAIN) {
                // Only this window is signed in, so a page or a file of the server opens here.
                let _ = window.navigate(to);
            }
            NewWindowResponse::Deny
        })
        .on_download(|webview, event| {
            if let DownloadEvent::Requested { destination, .. } = event {
                let Ok(folder) = webview.app_handle().path().download_dir() else { return false };
                let name = destination.file_name().map_or_else(|| "download".into(), PathBuf::from);
                *destination = free(&folder, &name);
            }
            true
        });
    let window = match place(app) {
        Some([x, y, wide, high]) => window.position(x, y).inner_size(wide, high),
        None => window,
    };
    #[cfg(feature = "trial")]
    let window = crate::trial::prepare(window);
    let window = window.build()?;
    let app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            // Agents go on, and what somebody typed stays.
            api.prevent_close();
            keep_place(&app);
            if let Some(window) = app.get_webview_window(MAIN) {
                let _ = window.hide();
            }
            mac::may_notice();
        }
    });
    Ok(())
}

/// Signs the window in and shows its first page, or the page that makes the first space, with the name of the folder.
pub fn enter(app: &AppHandle, first: Option<&str>, called: Option<&str>) -> Done<()> {
    let shell = app.state::<Shell>();
    let window = app.get_webview_window(MAIN).ok_or("there is no window")?;
    let port = shell.port().ok_or("there is no server")?;
    let home = Url::parse(&format!("http://127.0.0.1:{port}/"))?;
    if let Some(link) = first {
        let mut link = Url::parse(link)?;
        if let (Some(code), Some(called)) = (link.fragment().map(str::to_owned), called) {
            link.set_fragment(Some(&format!("{code}&space={}", encoded(called))));
        }
        return Ok(window.navigate(link)?);
    }
    let (cookie, to) = line::sign_in(port, &shell.code()?)?;
    // Without a domain, the engine would not know whose it is.
    window.set_cookie(Cookie::parse(format!("{cookie}; Domain=127.0.0.1"))?.into_owned())?;
    #[cfg(feature = "trial")]
    if crate::trial::stays_at_home() {
        return Ok(());
    }
    // A server that began again leaves the person where they were.
    let now = window.url()?;
    let stays =
        is_own(&now, Some(port)) && !now.path().ends_with("/sign-in") && !now.path().ends_with("/begin");
    Ok(window.navigate(if stays { now } else { home.join(&to)? })?)
}

fn again(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        if let Err(error) = enter(&app, None, None) {
            eprintln!("the window could not sign in again: {error}");
        }
    });
}

fn encoded(text: &str) -> String {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte);
    text.bytes()
        .map(|byte| if is_plain(byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") })
        .collect()
}

/// Brings the window back, as it was.
pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show().and_then(|()| window.unminimize()).and_then(|()| window.set_focus());
    }
}

pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(MAIN).is_some_and(|window| window.is_visible().unwrap_or(true))
}

/// Keeps where the window is, for the next start.
pub fn keep_place(app: &AppHandle) {
    let now = || -> tauri::Result<Option<String>> {
        let Some(window) = app.get_webview_window(MAIN) else { return Ok(None) };
        if window.is_fullscreen()? || window.is_minimized()? {
            return Ok(None);
        }
        let scale = window.scale_factor()?;
        let (at, size) = (
            window.outer_position()?.to_logical::<f64>(scale),
            window.inner_size()?.to_logical::<f64>(scale),
        );
        Ok(Some(format!("{} {} {} {}", at.x, at.y, size.width, size.height)))
    };
    if let Ok(Some(now)) = now() {
        let _ = fs::write(app.state::<Shell>().data().join("window"), now);
    }
}

/// Where the window was, if a screen still shows that.
fn place(app: &AppHandle) -> Option<[f64; 4]> {
    let known = read(&fs::read_to_string(app.state::<Shell>().data().join("window")).ok()?)?;
    let screens = app.available_monitors().ok()?;
    let screens = screens.iter().map(|screen| {
        let scale = screen.scale_factor();
        let (at, size) = (screen.position().to_logical::<f64>(scale), screen.size().to_logical::<f64>(scale));
        [at.x, at.y, size.width, size.height]
    });
    is_seen(known, screens).then_some(known)
}

fn read(kept: &str) -> Option<[f64; 4]> {
    let numbers: Vec<f64> = kept.split(' ').filter_map(|number| number.trim().parse().ok()).collect();
    let [x, y, wide, high] = numbers.try_into().ok()?;
    (wide >= 400.0 && high >= 300.0 && [x, y, wide, high].iter().all(|number: &f64| number.is_finite()))
        .then_some([x, y, wide, high])
}

/// Whether a person can take hold of the top of the window on one of the screens.
fn is_seen([x, y, wide, _]: [f64; 4], mut screens: impl Iterator<Item = [f64; 4]>) -> bool {
    let middle = x + wide / 2.0;
    screens.any(|[left, top, width, height]| {
        middle > left && middle < left + width && y >= top && y < top + height - 40.0
    })
}

/// A name in the folder that no file has yet.
fn free(folder: &Path, name: &Path) -> PathBuf {
    let first = folder.join(name);
    let part = |part: Option<&std::ffi::OsStr>| part.map(|part| part.to_string_lossy().into_owned());
    let (stem, end) = (part(name.file_stem()).unwrap_or_default(), part(name.extension()));
    let end = end.map(|end| format!(".{end}")).unwrap_or_default();
    let others = (2..).map(|n| folder.join(format!("{stem} {n}{end}")));
    std::iter::once(first).chain(others).find(|path| !path.exists()).unwrap_or_else(|| folder.join(name))
}

/// Opens an address in the browser of the system, if it is one for a browser.
fn outside(to: &Url) {
    if !["http", "https", "mailto"].contains(&to.scheme()) {
        return;
    }
    #[cfg(feature = "trial")]
    if crate::trial::noted(to) {
        return;
    }
    if let Err(error) = std::process::Command::new("/usr/bin/open").arg(to.as_str()).spawn() {
        eprintln!("{to} could not be opened: {error}");
    }
}

#[cfg(test)]
mod tests {
    use tauri::Url;

    use super::{encoded, is_own, is_seen, read};

    #[test]
    fn only_the_own_server_is_shown() {
        let own = |to: &str| is_own(&Url::parse(to).unwrap(), Some(4711));
        assert!(own("http://127.0.0.1:4711/s/a1/today"));
        for other in [
            "http://127.0.0.1:4712/",
            "https://127.0.0.1:4711/",
            "http://localhost:4711/",
            "http://127.0.0.1.evil.example:4711/",
            "http://127.0.0.1:4711@evil.example/",
        ] {
            assert!(!own(other), "{other}");
        }
        assert!(!is_own(&Url::parse("http://127.0.0.1/").unwrap(), None));
    }

    #[test]
    fn a_window_comes_back_only_where_a_screen_is() {
        let screens = || [[0.0, 0.0, 1500.0, 900.0]].into_iter();
        assert!(is_seen(read("40 30 1200 800").unwrap(), screens()));
        assert!(!is_seen(read("2600 30 1200 800").unwrap(), screens()));
        assert!(!is_seen(read("40 -900 1200 800").unwrap(), screens()));
        for wrong in ["", "1 2 3", "0 0 1 1", "a b c d", "NaN 0 900 900"] {
            assert_eq!(read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_name_of_a_folder_stays_one_word_of_the_link() {
        assert_eq!(encoded("Fern & hill#1"), "Fern%20%26%20hill%231");
    }
}
