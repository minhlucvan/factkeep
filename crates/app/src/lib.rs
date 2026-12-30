//! What people and agents can ask of Factkeep, over any store.
//!
//! Open a store, wrap it in [`Facts`], then ask or change. Every answer is data. Nothing here prints or ends the
//! program.

mod any_store;
mod ask;
mod author;
mod change;
mod csv;
mod documents;
mod edge;
mod error;
mod kinds;
mod load;
mod locks;
mod moving;
mod output;
mod project;
mod replay;
mod scopes;
mod settings;
mod shapes;
mod space;
mod surfaces;
mod views;
mod words;
mod yeses;

use std::sync::Arc;

use factkeep_contract::{Author, Clock, Store, Timestamp};

pub use any_store::{Address, AnyStore};
pub use ask::is_shown;
pub use author::author_from;
pub use change::Prepared;
pub use csv::{from_csv, to_csv};
pub use documents::{
    Bring, CardPart, DocumentCard, DocumentChange, DocumentChanged, DocumentDiffers, DocumentError,
    DocumentNote, FileLine, LookAsk, NewFile, PartText, change_document, document_card, document_part,
    is_office, look_at_file, look_for_keys, look_for_new_keys, no_text_by_name, searched_files, text_of_file,
    unseen_files, what_differs, words_of_files,
};
pub use edge::{Ahead, Copied, Hand, Origin, copy, look};
pub use error::{Error, Report, UnfitValue};
pub use factkeep_core::{Difference, KindDiffers, in_words, near, nearest, plain};
pub use factkeep_core::{visible, visible_json};
pub use factkeep_store_vault::{NotPushed, Problem, Pushed, VaultStore};
pub use kinds::{PageUnfit, fits_their_kinds, has_of_kind, kinds_of_pages, text_of, words_of};
pub use locks::unlocked;
pub use project::{PROJECT_FILE, Project, first_moment, from_toml, moment, system_clock};
pub use scopes::{Grip, in_scope, worker};
pub use settings::{with_settings, without_setting};
pub use shapes::{
    Built, Change, Check, Decision, Dependent, Explanation, Fields, Finding, Found, Moved, Place, Read,
    Reason, Search, Seen, Source, SourceSeen, UnderMandate, View, Went, Written, WrittenFact,
};
pub use space::{
    HandedProblem, HandedShown, HandedText, SpaceCheck, SpaceJoined, SpaceNow, SpaceProblem, SpaceText,
    ToWrite, both_sides, names_in, space_file, taken as taken_address,
};
pub use surfaces::Surfaces;
pub use views::{
    ViewAnswer, ViewFace, ViewGround, ViewOpened, ViewProblem, ViewSight, ViewText, view_from_text,
    view_text_now,
};
pub use words::{Looked, searched, writers};
pub use yeses::{Yeses, approved_checks, checks_now, has_what_it_approves, held_checks, yeses_of_kind};

/// The facts of one store, seen through one view.
///
/// It starts at the latest facts. [`Facts::at`] fixes it to a past view, which can neither write nor be turned
/// into another view, so whoever gets such a handle cannot look ahead.
pub struct Facts<S = AnyStore> {
    store: Arc<S>,
    clock: Clock,
    view: View,
    by: Author,
    /// The running copy that must stay in the scope of its tasks, if nobody else sees to that.
    instance: Option<String>,
    surfaces: Option<Arc<Surfaces>>,
}

impl<S: Store> Facts<S> {
    /// The latest facts of a store. Give it the clock the store was opened with.
    pub fn new(store: S, clock: Clock) -> Self {
        Self {
            store: Arc::new(store),
            clock,
            view: View::Latest,
            by: Author::default(),
            instance: None,
            surfaces: None,
        }
    }

    /// The same facts, with this author named on every change made through them.
    pub fn by(self, author: Author) -> Self {
        Self { by: author, ..self }
    }

    /// The same facts. While this running copy of the author holds tasks with a scope, they change only there.
    ///
    /// A server sees to that itself. Use this for a store without one.
    pub fn in_scope_of(self, instance: String) -> Self {
        Self { instance: Some(instance), ..self }
    }

    /// The same facts, which also stand in these files after every change.
    pub fn with_surfaces(self, surfaces: Option<Surfaces>) -> Self {
        Self { surfaces: surfaces.map(Arc::new), ..self }
    }

    /// The same store through another view. A past view refuses this.
    pub fn at(&self, view: View) -> Result<Self, Error> {
        if self.view != View::Latest {
            return Err(Error::FixedView);
        }
        Ok(Self {
            store: Arc::clone(&self.store),
            clock: Arc::clone(&self.clock),
            view,
            by: self.by.clone(),
            instance: self.instance.clone(),
            surfaces: self.surfaces.clone(),
        })
    }

    /// The moment to judge dates by: the date of a past view, or else the present.
    fn now(&self) -> Timestamp {
        match self.view {
            View::Latest => (self.clock)(),
            View::AsOf(date) | View::PublicBy(date) => date,
        }
    }
}
