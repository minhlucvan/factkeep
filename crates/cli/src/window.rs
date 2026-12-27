//! The window of an agent that this program waits for. When that is gone, nobody hears what it says, and it would keep
//! the place of the window for ever.
//!
//! An agent that waits no more without a word is worse than a program that is left. So only a sure sign ends one: Claude
//! Code names its own program in `CLAUDE_PID`, for a command and for a hook, and that program is around this one when
//! this one begins. The shell between them may end early. A terminal or a container that only kept the name is not in it.

use std::path::Path;
use std::time::Duration;

const LOOK: Duration = Duration::from_secs(1);

/// The number of the program that is the window.
pub struct Window(u32);

impl Window {
    /// `None` if nothing says it surely. Then this program goes on.
    pub fn around() -> Option<Self> {
        let named = std::env::var("CLAUDE_PID").ok()?.parse().ok()?;
        crate::runner::guard::is_around(named).then_some(Self(named))
    }

    pub fn is_gone(&self) -> bool {
        is_over(self.0)
    }
}

#[cfg(unix)]
fn is_over(id: u32) -> bool {
    use rustix::io::Errno;
    use rustix::process::{Pid, test_kill_process};
    // Any other answer means that it is there, and only belongs to somebody else.
    let id = i32::try_from(id).ok().and_then(Pid::from_raw);
    id.is_some_and(|id| test_kill_process(id) == Err(Errno::SRCH))
}

/// Windows does not say who started whom without more tools, so nothing is ever around a program there.
#[cfg(not(unix))]
fn is_over(_id: u32) -> bool {
    false
}

/// Whether the folder of this program was removed. One that has another name now, or was made again, is there.
pub fn is_removed(here: &Path) -> bool {
    let is_missing = |error: std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
    std::fs::metadata(here).is_err_and(is_missing) && std::env::current_dir().is_err_and(is_missing)
}

/// Ends this program, which only waits, soon after its window or its folder is gone. A server can keep a question open
/// for a minute, so this looks beside it. `gone` says how it ends if only the folder is gone.
pub fn end_with(here: &Path, gone: impl FnOnce() -> i32 + Send + 'static) {
    let (window, here) = (Window::around(), here.to_owned());
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(LOOK);
            if window.as_ref().is_some_and(Window::is_gone) {
                std::process::exit(0);
            }
            if is_removed(&here) {
                std::process::exit(gone());
            }
        }
    });
}
