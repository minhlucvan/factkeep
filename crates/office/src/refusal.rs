use crate::{Kind, Place};

/// Why a file was not read or not changed, and what to do next. Nothing was written.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// Something else, or an Office file of another family.
    #[error(
        "this is no Excel, Word or PowerPoint file that can be read here: send a .xlsx, .docx or .pptx file"
    )]
    NotOffice,
    /// A file from before 2007, or a binary one.
    #[error("this is an old or binary Office file ({0}): save it as {1} in Office and send that")]
    Old(&'static str, &'static str),
    /// It is encrypted.
    #[error("this file needs a password: take the password off in Office and send it again")]
    Locked,
    /// It is damaged, or built in a way that Office does not build files.
    #[error(
        "this file cannot be trusted at `{at}`: {problem}. Open it in Office, save it again and send that"
    )]
    Broken {
        /// The part, or `package`.
        at: String,
        /// What is wrong there.
        problem: String,
    },
    /// It is over a limit.
    #[error("this file is too large to look into: {0}. It can still be stored and downloaded whole")]
    TooLarge(String),
    /// Others are worked on right now. The file may be a good one.
    #[error(
        "other Office files are being worked on, and this one waited too long: try again in some seconds"
    )]
    Busy,
    /// It is signed.
    #[error(
        "this file is signed, and a change would break the signature: take the signature off in Office first"
    )]
    Signed,
    /// The edit is for another kind of file.
    #[error(
        "this edit does not fit a file for {0}: set cells in Excel, change words in Word, and name the slide in PowerPoint"
    )]
    WrongKind(Kind),
    /// The workbook has no such sheet.
    #[error("there is no sheet `{sheet}`: use one of {}", some(.sheets))]
    NoSheet {
        /// The name that was asked for.
        sheet: String,
        /// The names that are there.
        sheets: Vec<String>,
    },
    /// The presentation has no such slide.
    #[error("there is no slide {slide}: the presentation has {slides}, counted from 1")]
    NoSlide {
        /// The number that was asked for.
        slide: u32,
        /// How many there are.
        slides: usize,
    },
    /// The old words are nowhere.
    #[error(
        "the words `{0}` are not there: read the text again, and give words from one paragraph exactly as it has them"
    )]
    NotThere(String),
    /// The old words are in more than one place.
    #[error("the words `{words}` are there {} times, in {}: give more of the words around them", .places.len(), list(.places))]
    NotOnce {
        /// The old words.
        words: String,
        /// Every place that has them. A place that has them twice is named twice.
        places: Vec<Place>,
    },
    /// The place is part of something that must not be changed from here.
    #[error("{place} cannot be changed here, because {why}: change it in Office")]
    Belongs {
        /// The place.
        place: Place,
        /// What it belongs to.
        why: String,
    },
    /// The whole sheet or file must not be changed from here.
    #[error("{0}")]
    Closed(String),
    /// The edit itself makes no sense.
    #[error("{0}")]
    Invalid(String),
    /// The changed file did not read as it should. This is a fault in Factkeep.
    #[error(
        "the changed file did not read back as it should, so nothing was changed: change it in Office, and report this"
    )]
    ReadBack,
    /// One of several edits was refused, and so none was done.
    #[error("edit {number}: {refusal}. None of the edits was done")]
    Edit {
        /// Which edit, from 1.
        number: usize,
        /// Why.
        #[source]
        refusal: Box<Refusal>,
    },
}

impl Refusal {
    /// Says which edit was refused, if there are several. `edit` counts from 0.
    pub(crate) fn of(self, edit: usize, edits: usize) -> Self {
        if edits < 2 { self } else { Self::Edit { number: edit + 1, refusal: Box::new(self) } }
    }
}

/// The first of these names, and how many more there are.
fn some(names: &[String]) -> String {
    let named = names.get(..20).unwrap_or(names).join(", ");
    let more = names.len().saturating_sub(20);
    if more > 0 { format!("{named} and {more} others") } else { named }
}

fn list(places: &[Place]) -> String {
    let named: Vec<_> = places.iter().take(5).map(ToString::to_string).collect();
    let more = if places.len() > named.len() { " and others" } else { "" };
    named.join("; ") + more
}
