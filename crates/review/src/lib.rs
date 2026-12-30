//! A web app over any store, where a person sees what agents made, follows any number to its source, comments, and
//! approves or refuses.
//!
//! [`start`] runs it on the person's own computer. Another server can hold the same pages: it makes a [`Desk`] for each
//! person and sends on what [`Desk::answer`] gives.
//!
//! Everything in the store may have been written by a hostile agent, so the app treats all of it as text.

mod act;
mod api;
mod built;
mod change;
mod desk;
mod editor;
mod files;
mod folder;
mod http;
mod quoted;
mod seal;
mod server;
mod shapes;
mod view;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

use factkeep_contract::{Author, MAX_NAME, Store};

pub use act::Checked;
pub use api::{
    Answer, Asked, FrameSource, Saved, closed_frame, field, frame_policy, frame_source, open_frame,
};
pub use built::{built, built_named, built_page};
pub use desk::{Desk, NamesItsPage, ReadMandate, Refusal, Room};
pub use editor::{from_editor, to_editor};
pub use factkeep_core::{
    Approval, ApprovedCheck, Began, Clash, Field, FieldChange, FieldValue, FixedRule, Gives, Gone, Ground,
    Group, HOW_WE_WORK, Holds, Kind, KindOf, KindPage, Leads, Led, Link, Means, Names, NeedsPerson, Newest,
    OnlyPeople, PagePart, PageRow, Part, Past, ReadyKind, ReadySet, Renewed, RuleAbout, Said, SaidBy,
    SaidKind, Seen, Standard, Stands, Type, TypeOf, Unfitting, Unwritten, Worked, accepted_by,
    added_in_words, answered, approval, artifacts, below, beside_fields, by_a_person, covers_in_words, days,
    face, face_columns, face_words, field_changes, fields, first_sentence, fits, fixed_rules, for_whom,
    formula_in_words, gone, holds_now, in_one_line, in_order, is_all_their_own, is_missing, is_only_a_path,
    is_rule_for, is_standard, joined, kind_by_place, kind_in_words, kind_rule_in_words, kind_rule_problem,
    link_as_written, links, page_key, parts, properties_of_folder, properties_of_page, put_after, ready_sets,
    renewed, repeats, said_of, seen, settled_anew, stale_through, standard, type_of, unfit, value_since,
    value_story, verdicts, with_face, with_field, with_fields_of, with_standard, without, word_for,
    worked_values,
};
pub use files::{Files, ReadFile, is_picture};
use http::Listener;
pub use quoted::{New, quoted, renew, with_new};
pub use seal::SealError;
use seal::{Seal, Trust};
use server::Door;
pub use shapes::{ArtifactShown, BlockShown, FileShown, Form, Home, Standings, Stood};
pub use view::{short as value_in_words, words_shown};

/// How to start the app.
#[derive(Clone, Debug)]
pub struct Options {
    /// Where to listen on this computer. Use 0, which takes a free port that no other program can know beforehand.
    /// A program that had a fixed port before the app did can keep a hold on that address in the browser.
    pub port: u16,
    /// The person's name, shown beside what they write.
    pub by: String,
    /// A name for this store that never changes and that no other store has. An approval counts only in its own store.
    pub store: String,
    /// How many minutes the person's days are ahead of UTC. A store may say it itself, and that comes first.
    pub utc_offset: i32,
    /// The file with the key that seals decisions. It is made if it does not exist. Keep it outside the store.
    pub seal_key: PathBuf,
    /// The folder of large files, each named by its SHA-256, if there is one.
    pub files: Option<PathBuf>,
    /// Reads a mandate, so that a person sees what a yes to it means.
    pub mandate: ReadMandate,
}

/// Why the app did not start.
#[derive(Debug, thiserror::Error)]
pub enum StartError {
    /// The address is taken or not allowed.
    #[error("cannot listen on 127.0.0.1:{0}: {1}. Close the program that uses it, or choose another port")]
    Listen(u16, String),
    /// The person's name cannot be written into a store.
    #[error(
        "{0:?} cannot be the name of the person: use 1 to {MAX_NAME} characters in one line, with no space at either end"
    )]
    Name(String),
    /// The key file cannot be used.
    #[error(transparent)]
    Seal(#[from] SealError),
    /// The system gave no random bytes.
    #[error("the system gave no random bytes for the secret: {0}")]
    Random(std::io::Error),
}

/// The running app. It stops when this is dropped.
pub struct App {
    link: String,
    listener: Arc<Listener>,
    thread: Option<JoinHandle<()>>,
}

impl App {
    /// The link to open. It holds this start's secret, so give it only to the person.
    pub fn link(&self) -> &str {
        &self.link
    }

    /// Goes on until the program is stopped.
    pub fn wait(mut self) {
        // If the thread failed, it has said so itself.
        self.thread.take().into_iter().for_each(|thread| drop(thread.join()));
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.listener.stop();
            let _ = thread.join();
        }
    }
}

/// Starts the app on this computer only, and returns at once.
pub fn start<S: Store + 'static>(store: Arc<S>, options: Options) -> Result<App, StartError> {
    let Options { port, by, store: name, utc_offset, seal_key, files, mandate } = options;
    if !Author::fits(&by) {
        return Err(StartError::Name(by));
    }
    let seal = Seal::open(&seal_key, name)?;
    let secret = seal::secret().map_err(StartError::Random)?;
    let listen = |error: std::io::Error| StartError::Listen(port, error.to_string());
    let listener = Listener::new(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).map_err(listen)?;
    let address = listener.address().map_err(listen)?.to_string();
    let link = format!("http://{address}/#open={secret}");
    let (listener, door) = (Arc::new(listener), Door { address, secret });
    let room = Room::new(Trust::Seal(seal), utc_offset, Files::folder(files), mandate);
    let desk = Desk::new(store, by, Arc::new(room));
    let serving = Arc::clone(&listener);
    let thread = std::thread::spawn(move || server::serve(&serving, &door, &desk));
    Ok(App { link, listener, thread: Some(thread) })
}
