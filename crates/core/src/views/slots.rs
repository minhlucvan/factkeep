//! What stands in braces: `{count}`, `{this.Stock}`, `{today+30}`, `{me}`. Two braces are one that people see.

use factkeep_contract::ViewFile;

/// Something that the view knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    /// A setting, or something worked out.
    Name(String),
    /// The page that is open.
    This,
    /// A property of that page.
    OfThis(String),
    /// The day of whoever looks, and so many days before or after it.
    Today(Option<Days>),
    /// Whoever looks.
    Me,
}

/// How many days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Days {
    /// This many.
    Fixed,
    /// As a setting says.
    Setting(String),
}

/// A part of a text, as it stands there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Piece<'a> {
    Words(&'a str),
    /// With the braces, as they were written.
    Slot(Slot, &'a str),
}

const MOST_DAYS: u32 = ViewFile::MOST_DAYS;

/// These mean something already.
pub(super) const TAKEN: [&str; 3] = ["today", "this", "me"];

/// Whether something in a view can be called this.
pub(super) fn is_name(name: &str) -> bool {
    name.starts_with(char::is_alphabetic) && name.chars().all(|sign| sign.is_alphanumeric() || sign == '_')
}

/// The parts of a text, or why it cannot be read.
pub(super) fn pieces(text: &str) -> Result<Vec<Piece<'_>>, String> {
    let mut found = Vec::new();
    let (mut start, mut at) = (0, 0);
    while let Some(next) = text[at..].find('{').map(|next| at + next) {
        if text[next..].starts_with("{{") {
            at = next + 2;
            continue;
        }
        let end = text[next..].find('}').map(|end| next + end);
        let end = end.ok_or("a `{` is open and never closed: write `{{` for a brace that people see")?;
        if start < next {
            found.push(Piece::Words(&text[start..next]));
        }
        found.push(Piece::Slot(slot(text[next + 1..end].trim())?, &text[next..=end]));
        (start, at) = (end + 1, end + 1);
    }
    if start < text.len() {
        found.push(Piece::Words(&text[start..]));
    }
    Ok(found)
}

/// What the text is, if nothing stands beside it.
pub(super) fn alone(pieces: &[Piece<'_>]) -> Option<Slot> {
    match pieces {
        [Piece::Slot(slot, _)] => Some(slot.clone()),
        _ => None,
    }
}

/// Whether these words are a number of days that can be counted from today.
pub(super) fn is_days(words: &str) -> bool {
    words.parse::<u32>().is_ok_and(|days| days <= MOST_DAYS)
}

/// Whether the word can stand in braces for a property of the open page.
pub(super) fn fits_in_braces(word: &str) -> bool {
    let text = format!("{{this.{word}}}");
    pieces(&text).ok().and_then(|pieces| alone(&pieces)) == Some(Slot::OfThis(word.to_owned()))
}

fn slot(inside: &str) -> Result<Slot, String> {
    if let Some(word) = inside.strip_prefix("this.").map(str::trim).filter(|word| !word.is_empty()) {
        return Ok(Slot::OfThis(word.to_owned()));
    }
    // `{today_count}` is a name like any other.
    let days = inside.strip_prefix("today").map(str::trim_start);
    if let Some(days) = days.and_then(|days| days.strip_prefix(['+', '-'])).map(str::trim) {
        return match days {
            days if is_days(days) => Ok(Slot::Today(Some(Days::Fixed))),
            name if is_name(name) => Ok(Slot::Today(Some(Days::Setting(name.to_owned())))),
            _ => Err(format!(
                "after `today` comes `+` or `-` with 0 to {MOST_DAYS} days or a setting, such as `{{today+30}}`"
            )),
        };
    }
    match inside {
        "this" => Ok(Slot::This),
        "today" => Ok(Slot::Today(None)),
        "me" => Ok(Slot::Me),
        name if is_name(name) => Ok(Slot::Name(name.to_owned())),
        _ => {
            Err("between `{` and `}` stands one name, such as `{count}`, `{this.Stock}` or `{today}`".into())
        }
    }
}
