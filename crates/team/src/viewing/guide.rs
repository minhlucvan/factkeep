//! What there is to build a view with, for whoever asks. It is short, because an agent reads all of it.

use std::collections::BTreeMap;

use factkeep_contract::{Property, Store, type_name};

use crate::Error;
use crate::shapes::{AskViewGuide, Role, ViewGuide, Who};
use crate::team::Team;

/// The most bytes of the whole answer. What does not fit is named, and asked for one by one.
const MOST: usize = 5_900;

const HOW: &str = "A view is one file, `view.toml`: what it `read`s, what it `work`s out, and what it `show`s. Write no \
    numbers that Factkeep can work out. `only` has conditions with `property`, `test` (is, is_not, has, under, over, \
    empty, filled) and `value`. A `work` has `of` (a read), `how` (count, sum, average, smallest, largest, share), \
    and maybe `field`, `by` and `each` (day, week, month, year). In braces stand names of `work` and `can_set`, and \
    `{today}`, `{today-7}`, `{me}`, `{this}` and `{this.PROPERTY}` of the open page. Every page has `title`, \
    `page.state`, `page.changed`, `page.changed_by` and `page.place`. `Supplier.Phone` goes one step to another page. \
    Try the file until it has no faults, and then save it as `views/NAME`. A person says yes to it.";

const LOOKS: [(&str, &str); 14] = [
    ("number", "value, label"),
    ("table", "rows, fields, most"),
    ("board", "rows, by, fields, most"),
    ("cards", "rows, fields, most"),
    ("list", "rows, fields, most"),
    ("calendar", "rows, by, fields"),
    ("bars", "rows, fields, most, mark"),
    ("line", "rows, by, fields, mark"),
    ("progress", "value, of, label"),
    ("text", "text"),
    ("columns", "in"),
    ("stack", "in"),
    ("view", "view, set"),
    ("html", "file"),
];

/// Files that work in any space, because they name nothing that belongs to one.
const EXAMPLES: [&str; 3] = [
    r#"view = 1
title = "What waits for a yes"

[read.waits]
below = "/"
only = [{ property = "page.state", test = "is", value = "waits" }]
fields = ["title", "page.changed_by", "page.changed"]

[work.count]
of = "waits"
how = "count"

[[show]]
look = "number"
value = "{count}"
label = "to decide"

[[show]]
look = "table"
rows = "waits"
most = 10
"#,
    r#"view = 1
title = "What changed"

[can_set.since]
type = "date"
start = "{today-7}"
label = "Since"

[read.new]
below = "/"
only = [{ property = "page.changed", test = "over", value = "{since}" }]
sort = { property = "page.changed", down = true }
fields = ["title", "page.changed"]

[[show]]
look = "list"
rows = "new"
"#,
    r#"view = 1
title = "Changes for each month"

[read.pages]
below = "/"
fields = ["title", "page.changed"]

[work.months]
of = "pages"
how = "count"
by = "page.changed"
each = "month"

[[show]]
look = "bars"
rows = "months"
"#,
];

impl<S: Store> Team<S> {
    /// What there is to build a view with. It names only kinds that this reader may read. Needs `read`.
    pub async fn view_guide(&self, who: &Who, ask: &AskViewGuide) -> Result<ViewGuide, Error> {
        self.may(who, Role::Read, "reading how to make a view")?;
        let ground = self.facts().view_ground(|record| self.opens(who, &record.key, record), 0).await?;
        let mut guide = ViewGuide {
            how: HOW.to_owned(),
            looks: LOOKS.iter().map(|(look, words)| ((*look).to_owned(), (*words).to_owned())).collect(),
            kinds: BTreeMap::new(),
            more: Vec::new(),
            examples: EXAMPLES.iter().map(|&example| example.to_owned()).collect(),
        };
        let kinds = ground.kinds().map(|(word, _, properties)| (word, properties));
        // A kind without properties gives a view nothing that a place does not give too.
        let kinds = kinds.filter(|(_, properties)| properties.iter().any(|one| !one.removed));
        if let Some(wanted) = &ask.kind {
            let mut kinds = kinds;
            let (word, properties) = kinds.find(|(word, _)| word == wanted).ok_or_else(|| {
                Error::Invalid(format!(
                    "there is no kind `{wanted}` with properties: ask without `kind` for all"
                ))
            })?;
            guide.kinds.insert(word.to_owned(), in_words(properties));
            return Ok(guide);
        }
        let kinds: Vec<_> = kinds.collect();
        // Each name has room first, so that none is missing.
        let names: usize = kinds.iter().map(|(word, _)| word.len() + 4).sum();
        let mut left = MOST.saturating_sub(size(&guide) + names);
        for (word, properties) in kinds {
            let words = in_words(properties);
            let takes = size(&words) + 4;
            if takes <= left {
                left -= takes;
                guide.kinds.insert(word.to_owned(), words);
            } else {
                guide.more.push(word.to_owned());
            }
        }
        Ok(guide)
    }
}

/// How many bytes it takes in an answer.
fn size(what: &impl serde::Serialize) -> usize {
    serde_json::to_string(what).map_or(MOST, |text| text.len())
}

/// Each property as a file names it, such as `Stock (number, g)` or `Supplier (page, supplier)`.
fn in_words(properties: &[Property]) -> Vec<String> {
    let one = |property: &Property| {
        let kind = property.kind.map_or("words", factkeep_contract::FieldKind::word);
        let to = property.to.as_ref().and_then(|to| type_name(&to.key));
        let more = property.unit.as_deref().or(to).map(|more| format!(", {more}")).unwrap_or_default();
        format!("{} ({kind}{more})", property.called())
    };
    properties.iter().filter(|property| !property.removed).map(one).collect()
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Look, ViewFile};

    use super::*;

    #[test]
    fn it_names_every_look_and_its_examples_are_files() {
        let looks: Vec<Look> =
            LOOKS.iter().map(|(look, _)| serde_json::from_value((*look).into()).unwrap()).collect();
        assert!(looks.contains(&Look::Calendar) && looks.contains(&Look::Stack));
        for example in EXAMPLES {
            factkeep_app::from_toml::<ViewFile>(example).unwrap();
        }
        let whole = size(&EXAMPLES) + size(&HOW) + size(&LOOKS);
        assert!(whole < 4_000, "{whole} bytes leave little room for kinds");
    }
}
