# A collection knows its properties

## Why

A view names a property by the word in the front matter. If someone renames the property, the view goes empty and says nothing. A type is guessed from the rows, or set by that same word. Nobody can tell "never filled in" from "empty on purpose". And the accepted rule for schemas would refuse a page because one value is misspelled, which stops people in the middle of their work.

This is the second half of `keep-identity`. It is a plan of its own, because it touches the collection and not the stores, and can be built beside it.

**A property belongs to one folder, and that is not enough.** On 27 December 2026 the owner asked for data with a meaning in each space, built in or their own, such as a list of products or of future dates. Agents work on them, and they give relations, views and checks. A page stays Markdown, and its key numbers can stand in its text.

## What Changes

- **A property has an id, a shown name, the word in the files, older words and a type.** They stand in the collection. The value stays in the page, so a rename changes no page and costs no yes.
- **A save of a page never fails for a property.** The answer has hints, such as "did you mean `Done`?".
- **A place can be strict for facts,** and a yes can wait for required properties. A person approves such a rule.
- **Missing and empty are two things.**
- **A relation stands on one page,** and the other side is worked out.
- **A view points to ids,** and has "and", "or", "not" and several sorts. If a property is gone, the view says so.
- **A type belongs to the space.** It is a page `types/product`, which says in plain words what a product is, with its properties beside it. A page has a type by the word `type`, or by its folder, or none.
- **A view shows a folder or a type,** wherever its pages lie.
- **A few meanings that the program knows,** such as `when`. So "what comes next" finds deliveries and events together.
- **A number has a unit and limits. A value can be the only one of its kind.** All of it gives hints.
- **A number in the text is tied to its property** with a normal link: `[1.50](#price)`. One change changes both.
- **A page has a sign, a colour and a cover,** and people put the pages below a page in order.
- **A coloured box and a part that opens** are plain Markdown, as other programs write them.
- **A number in the text can be tied to another page,** which is shown and judged, and never rewritten by itself.
- **Six types are ready to take:** person, organisation, product, event, decision, measured value.
- **BREAKING:** the views of a collection get format 2. The ones of today are still read.

## Capabilities

### New Capabilities

- `properties`: what a property is, its types, choices and hints
- `collection-views`: what a view asks, and what it says when something is missing
- `relations`: one home for a link between pages, and the other side
- `schemas`: strict places for facts, and what a yes can wait for
- `types`: what a page is, wherever it lies
- `ties`: a value of this page or another one in the words of a page
- `page-look`: sign, colour, cover, the order of pages, boxes

### Modified Capabilities

None in the archived specs. `page-editing` says how a collection is shown, and stays as it is.

## Impact

- **Owner of the change:** `crates/contract` for the shapes, `crates/core` for the rules. Then `app`, `team` and `server`. No new import rule and no new package
- **It changes [[D-schemas-are-json-schema]]:** a schema blocks no page, and it stands in its place instead of below `sys/schemas/`. The rest stays. The new note is [[D-schemas-help-pages]]
- **`types/` at the top of a space becomes a place with power,** like `handbook`. A page that stands there today is a type afterwards. That changes nothing in other pages, but a page that moves there needs a new yes
- **After `keep-one-tree`:** the types name each other by id. It owns the tree, and this change owns the types. The [design](design.md) says who writes which file
- **Other plans:** `save-the-index` keeps the values and the other side of relations. `describe-one-interface` carries the hints. The app draws all this in `build-the-app-on-a-client`

## Not in this change

- Formulas, sums over relations, several currencies in one property, rules across pages
- Types that several spaces share. Copy the page
- Import of an ontology, and export to the names of schema.org
- A relation that is stored on both sides
- Rewriting old pages when a word changes
