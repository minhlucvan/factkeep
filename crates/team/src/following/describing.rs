//! What a result says of itself in the list where it goes, and the sign of the pages of a work.

use factkeep_contract::{
    Artifact, Body, Collection, Color, Face, Fact, FieldKind, Key, Mandate, Property, Store, views_of,
};
use factkeep_core::{FieldValue, Said, face, fields, said_of, with_face, with_field};

use crate::Error;
use crate::team::Team;

impl<S: Store> Team<S> {
    /// Fills "Kind" and "Used in" of a page that goes to this place, if the list there has them and its author said
    /// nothing. `work` is the page of the work that made it. Such a page also gets the sign of a document, if its author
    /// chose none. No other word of it changes, and nothing is described that the list does not have. Only text has room for
    /// properties, so a file goes there as it is.
    pub(crate) async fn describe(
        &self,
        fact: &mut Fact,
        place: &Key,
        work: Option<&Key>,
    ) -> Result<(), Error> {
        let Some(Ok(mut page)) = Artifact::read(fact) else { return Ok(()) };
        let Body::Markdown(text) = &page.body else { return Ok(()) };
        let above = self.lists_above(place).await?;
        let described = above.iter().map(|one| &one.properties).find(|all| !all.is_empty());
        let properties = described.map_or(&[][..], Vec::as_slice);
        let of_kind = |name: &str, kind| {
            let is_it = |one: &&Property| !one.removed && (one.called() == name || one.field == name);
            properties.iter().find(is_it).filter(|one| one.kind == Some(kind))
        };
        let mut said = Vec::new();
        let has_word = |one: &&Property| {
            one.choice(DOCUMENT).is_some_and(|choice| !choice.removed && choice.word == DOCUMENT)
        };
        if let Some(property) = of_kind("Kind", FieldKind::Choice).filter(has_word) {
            said.push((property, DOCUMENT.to_owned()));
        }
        if let Some((property, work)) = of_kind("Used in", FieldKind::Page).zip(work) {
            said.push((property, format!("[[{work}]]")));
        }
        let mut now = text.clone();
        for (property, value) in said {
            if matches!(said_of(property, &fields(&now)), Said::Missing | Said::Empty) {
                // Front matter that nobody can change without guessing stays as it is.
                now = with_field(&now, &property.field, &FieldValue::One(value)).unwrap_or(now);
            }
        }
        // A mandate says in its own words all that it means.
        if work.is_some() && !Mandate::is_place(place) {
            let is_taken = |word: &str| above.iter().any(|one| one.takes(word));
            let look = face(&fields(&now), &is_taken);
            if look.icon.is_none() {
                let look = Face { icon: Some("doc".into()), color: Some(Color::Grey), ..look };
                // A word that means something else to this page stays, and then it has no sign.
                now = with_face(&now, &look, &is_taken).unwrap_or(now);
            }
        }
        if now != *text {
            page.body = Body::Markdown(now);
            fact.value = page.to_value();
        }
        Ok(())
    }

    /// How each place above this address shows its pages, the nearest first.
    async fn lists_above(&self, page: &Key) -> Result<Vec<Collection>, Error> {
        let above =
            page.as_str().rmatch_indices('/').filter_map(|(end, _)| Key::parse(&page.as_str()[..end]).ok());
        let views: Vec<Key> = above.map(|place| views_of(Some(&place))).chain([views_of(None)]).collect();
        let mut found = self.newest(views.iter().cloned().collect()).await?;
        Ok(views.iter().filter_map(|key| Collection::read(&found.remove(key)?.fact)?.ok()).collect())
    }

    /// The words of an empty page at this address with the sign of a list on blue, as the app shows work everywhere. Where
    /// one of these words is a property of the pages, it says something else, and so the page stays empty.
    pub(super) async fn sign_of_work(&self, page: &Key) -> Result<String, Error> {
        let above = self.lists_above(page).await?;
        let look = Face { icon: Some("list".into()), color: Some(Color::Blue), ..Face::default() };
        Ok(with_face("", &look, &|word| above.iter().any(|one| one.takes(word))).unwrap_or_default())
    }
}

/// What people call a page with text, among pictures and tables.
const DOCUMENT: &str = "Document";
