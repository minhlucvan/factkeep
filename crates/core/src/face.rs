//! Which fields of a page only say how it looks. The words `icon`, `color` and `cover` can also be what a page is about, and
//! then they stay properties like all others.

use std::collections::BTreeSet;

use factkeep_contract::{Color, Cover, Face};

use crate::fields::{Field, FieldValue, Unwritten, fields, with_field};

const WORDS: [&str; 3] = [Face::ICON, Face::COLOR, Face::COVER];

/// The look that a page chose, without a picture of its own: where a link leads, only who knows the other pages can say.
/// `is_taken` says whether a word is a property here, because somebody described it or a view
/// asks for it. See [`Collection::takes`](factkeep_contract::Collection::takes).
#[must_use]
pub fn face(page: &[Field], is_taken: &dyn Fn(&str) -> bool) -> Face {
    let one = |word: &str| {
        let mut all = page.iter().filter(|field| field.name == word && !is_taken(word));
        match (all.next().map(|field| &field.held), all.next()) {
            (Some(FieldValue::One(value)), None) => Some(value),
            _ => None,
        }
    };
    let icon = one(Face::ICON).filter(|word| Face::is_sign(word)).cloned();
    // Without a sign it is more likely the colour of what the page is about.
    let color = one(Face::COLOR).filter(|_| icon.is_some());
    Face {
        color: color.and_then(|word| Color::ALL.into_iter().find(|one| one.word() == word)),
        cover: one(Face::COVER).and_then(|word| Cover::ALL.into_iter().find(|one| one.word() == word)),
        picture: None,
        icon,
    }
}

/// The fields of this page that only say how it looks. Whoever shows its properties leaves them out.
#[must_use]
pub fn face_words(page: &[Field], is_taken: &dyn Fn(&str) -> bool) -> BTreeSet<&'static str> {
    let Face { icon, color, cover, .. } = face(page, is_taken);
    let is_there = [icon.is_some(), color.is_some(), cover.is_some()];
    WORDS.into_iter().zip(is_there).filter_map(|(word, is_there)| is_there.then_some(word)).collect()
}

/// The words that no table of these pages has as a column: those that only say how a page looks on every page that has
/// them. If one page means something else by it, all values are shown.
#[must_use]
pub fn face_columns<'a>(
    pages: impl IntoIterator<Item = &'a [Field]>,
    is_taken: &dyn Fn(&str) -> bool,
) -> BTreeSet<&'static str> {
    let mut left: BTreeSet<&str> = WORDS.into_iter().filter(|word| !is_taken(word)).collect();
    for page in pages {
        // Few pages have one of these words.
        if page.iter().any(|field| left.contains(&*field.name)) {
            let looks = face_words(page, is_taken);
            left.retain(|word| looks.contains(word) || page.iter().all(|field| field.name != *word));
        }
    }
    left
}

/// The text of the page with this look. All other bytes stay.
///
/// # Errors
///
/// If the page uses one of these words for something else, or the look cannot be read again.
pub fn with_face(text: &str, wanted: &Face, is_taken: &dyn Fn(&str) -> bool) -> Result<String, Unwritten> {
    if wanted.icon.as_ref().is_some_and(|word| !Face::is_sign(word)) {
        return Err(Unwritten::Unsayable("this is no sign of the app: take one from its list, or an emoji"));
    }
    if wanted.color.is_some() && wanted.icon.is_none() {
        return Err(Unwritten::Unsayable("a colour stands behind a sign: choose a sign too"));
    }
    if wanted.cover.is_some() && wanted.picture.is_some() {
        return Err(Unwritten::Unsayable("a page has one cover: leave out `cover` or `picture`"));
    }
    let page = fields(text);
    let now = face(&page, is_taken);
    let looks = face_words(&page, is_taken);
    let words = |face: &Face| {
        let own = face.picture.as_ref().map(|image| format!("[[{image}]]"));
        let cover = face.cover.map(|one| one.word().to_owned()).or(own);
        [face.icon.clone(), face.color.map(|one| one.word().to_owned()), cover]
    };
    let mut made = text.to_owned();
    for ((word, was), new) in WORDS.into_iter().zip(words(&now)).zip(words(wanted)) {
        if was == new {
            continue;
        }
        let is_data = page.iter().any(|field| field.name == word && field.held != FieldValue::Nothing);
        if is_taken(word) || is_data && !looks.contains(word) {
            return Err(Unwritten::Unsayable(
                "the page uses `icon`, `color` or `cover` for something else: look at its properties",
            ));
        }
        made = with_field(&made, word, &new.map_or(FieldValue::Nothing, FieldValue::One))?;
    }
    Ok(made)
}

#[cfg(test)]
mod tests;
