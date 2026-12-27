# A collection knows its properties

## Why

A view names a property by the word in the front matter. If someone renames the property, the view goes empty and says nothing. A type is guessed from the rows, or set by that same word. Nobody can tell "never filled in" from "empty on purpose". And the accepted rule for schemas would refuse a page because one value is misspelled, which stops people in the middle of their work.

This is the second half of `keep-identity`. It is a plan of its own, because it touches the collection and not the stores, and can be built beside it.

## What Changes

- **A property has an id, a shown name, the word in the files, older words and a type.** They stand in the collection. The value stays in the page, so a rename changes no page and costs no yes.
- **A save of a page never fails for a property.** The answer has hints, such as "did you mean `Done`?".
- **A place can be strict for facts,** and a yes can wait for required properties. A person approves such a rule.
- **Missing and empty are two things.**
- **A relation stands on one page,** and the other side is worked out.
- **A view points to ids,** and has "and", "or", "not" and several sorts. If a property is gone, the view says so.
- **BREAKING:** the views of a collection get format 2. The ones of today are still read.

## Capabilities

### New Capabilities

- `properties`: what a property is, its types, choices and hints
- `collection-views`: what a view asks, and what it says when something is missing
- `relations`: one home for a link between pages, and the other side
- `schemas`: strict places for facts, and what a yes can wait for

### Modified Capabilities

None in the archived specs. `page-editing` says how a collection is shown, and stays as it is.

## Impact

- **Owner of the change:** `crates/contract` for the shapes, `crates/core` for the rules. Then `app`, `team` and `server`. No new import rule and no new package
- **It changes [[D-schemas-are-json-schema]]:** a schema blocks no page, and it stands in its place instead of below `sys/schemas/`. The rest stays. The new note is [[D-schemas-help-pages]]
- **Other plans:** `save-the-index` keeps the values and the other side of relations. `describe-one-interface` carries the hints. The app draws all this in `build-the-app-on-a-client`

## Not in this change

- Money, ranges of days, formulas over properties
- A relation that is stored on both sides
- Rewriting old pages when a word changes
