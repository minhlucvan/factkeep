//! What only the system can ask and say: a question, a notice.

use std::sync::mpsc::channel;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn};
use objc2_foundation::{NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest, UNUserNotificationCenter,
};
use tauri::AppHandle;

/// Asks a question from any thread but the one that draws. True is the first button.
pub fn ask(app: &AppHandle, title: &str, says: &str, yes: &str, no: &str) -> bool {
    let (tell, told) = channel();
    let [title, says, yes, no] = [title, says, yes, no].map(str::to_owned);
    let asked = app.run_on_main_thread(move || {
        let _ = tell.send(ask_here(&title, &says, &yes, &no));
    });
    asked.is_ok() && told.recv().unwrap_or(false)
}

/// Asks a question on the thread that draws.
pub fn ask_here(title: &str, says: &str, yes: &str, no: &str) -> bool {
    #[cfg(feature = "trial")]
    if let Some(answer) = crate::trial::answer(title) {
        return answer == yes;
    }
    let Some(here) = MainThreadMarker::new() else { return false };
    let alert = NSAlert::new(here);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(says));
    alert.addButtonWithTitle(&NSString::from_str(yes));
    alert.addButtonWithTitle(&NSString::from_str(no));
    alert.runModal() == NSAlertFirstButtonReturn
}

/// Says something with one button from any thread but the one that draws, and waits until it is read.
pub fn tell(app: &AppHandle, title: &str, says: &str) {
    let (said, heard) = channel();
    let [title, says] = [title, says].map(str::to_owned);
    let asked = app.run_on_main_thread(move || {
        say_here(&title, &says);
        let _ = said.send(());
    });
    if asked.is_ok() {
        let _ = heard.recv();
    }
}

/// Says something on the thread that draws, and waits until it is read.
pub fn say_here(title: &str, says: &str) {
    #[cfg(feature = "trial")]
    if crate::trial::answer(title).is_some() {
        return;
    }
    let Some(here) = MainThreadMarker::new() else { return };
    let alert = NSAlert::new(here);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(says));
    alert.runModal();
}

/// Asks the person once whether the app may show notices. The system keeps the answer.
pub fn may_notice() {
    #[cfg(feature = "trial")]
    if crate::trial::is_on() {
        return;
    }
    let done = RcBlock::new(|_, _: *mut NSError| {});
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert, &done);
}

/// Shows a notice of the system. A second one with the same name takes the place of the first.
pub fn notice(name: &str, title: &str, says: &str) {
    #[cfg(feature = "trial")]
    if crate::trial::notice(title, says) {
        return;
    }
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(says));
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(name),
        &content,
        None,
    );
    UNUserNotificationCenter::currentNotificationCenter()
        .addNotificationRequest_withCompletionHandler(&request, None);
}
