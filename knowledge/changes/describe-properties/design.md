# Design

## Context

The views of a place are an artifact at `PLACE/collection.views`, with the types that a person set: `Views` in `crates/contract/src/collection.rs`. A field of a page is read from its front matter by `crates/core/src/fields.rs`, and small edits leave every other byte alone. There is no schema in the code yet, only the decision.

## Goals / Non-Goals

**Goals:** a rename is one write in one place. The files of people stay as they wrote them.
**Non-goals:** a database with a fixed shape. Guessing for ever: a property is described once somebody uses it in a view or names it.

## 1. Where it stands

Two files in the place, because they need two rights:

| File | Holds | Who |
| --- | --- | --- |
| `PLACE/collection.views` | Properties and views | Whoever may write |
| `PLACE/collection.rules` | Strict for facts, and what a yes waits for | Only a version that a person approved counts, as for the rule of a folder |

One file for both was rejected: an agent that adds a view could then take a rule away.

The nearest place above a page that describes properties counts, and only that one. A view uses the properties of its own place.

## 2. A property

```json
{"id": "p-7k3m", "name": "Stock left", "field": "stock_g", "was": ["stock"], "type": "number"}
```

- `id` is made when the property is described, and never used again in this collection. One that was removed stays with a mark, so that a view can say its name.
- `name` is what people read. Without it, the app makes words from `field`, as today.
- `field` is the word in the front matter. A new value is written under it.
- `was` are older words. A page that has one of them has the property, and an edit of its value keeps its word, so the edit stays small.
- **A page with two words for one property shows both** and says so. It never chooses.

**A rename changes only `name`.** To change the word in the files too is a second, separate step: `field` changes, the old word goes to `was`, and no page is touched. Rejected: rewrite all pages. Each would get a new version and lose its yes.

**A choice** works the same way: an id, the word, and older words. A page with the old word shows the new one.

**A type** is one of: text, number, choice, several choices, status, date, date and time, yes or no, person or agent, page, file. A change of the type changes no value. What cannot be read as the new type stands there as it is written, with a mark, and the answer says how many there are, before the change and after.

## 3. Missing, empty and wrong

| In the page | It means | In a filter |
| --- | --- | --- |
| The word is not there | Nobody ever said | `missing`, and also `empty` |
| `stock_g:` or `null` | Empty on purpose | `empty` |
| `stock_g: ""` | Empty words. It counts as empty, and stays as written | `empty` |
| `stock_g: many` for a number | A value that does not fit | `unfit`, and never as 0 |

`empty` finds the first three. **This is new for the third,** and for the word `null`: until now two quotation marks were a value, so `filled` found them, and they made a group without a name. It is the only difference between the first format and what it showed before. A set of random collections compares the two.

If a page has two words for one property and they differ, nobody can say whether it belongs into a view that asks for this property. Such pages are told apart as unclear, and stand in no result. As a group, the page stands in both.

A field that nobody described yet has its word instead of an id, as `field:stock`. So a view in an address can name it without a write. Saving the view gives it an entry and an id.

## 4. Hints, and never a refusal

A save answers with what it wrote and with `hints`: the property, what is unusual, and the nearest good value if there is one. The nearest one is found in the choices and the words of the collection, without accents and capitals. A hint changes nothing by itself. An agent gets the same hints as a person, and at most ten, with the number of the rest.

**Rejected:** refuse a page that does not fit, as the decision says today. People would leave the words outside, and an agent would write something wrong that fits.

## 5. Strict places

Facts that machines read may need a wall. So `collection.rules` can hold:

- `facts`: a shape in JSON Schema, with the words that `D-schemas-are-json-schema` allows. The word `pattern` is refused by name for now: it needs regular expressions, no part of the program has them, and this plan brings in no new package. It holds for values that are no page, at and below this place. All its rules for change stay: stored facts are never rewritten, `check` lists those that do not fit, a dry run says how many.
- `before_yes`: properties that must be filled before a person can approve a page here. The page says which are missing beside the yes. A save works all the same.

If a place moves, its rule moves along and waits for a new yes, as each page that gives power does in `keep-identity`. Until then the last approved rule still holds there, because a wall must not fall by a move.

A commit names the version of the rule that it was checked against. So a rule that changes at the same moment is not missed. A vault that is changed by hand is not stopped by anything: `check` lists what does not fit.

**If the place is a store that anyone can write to without a server,** the wall stands in `crates/app`, like all rules that need to read something first. A program that calls the store by itself goes around it. `check` finds that.

## 6. A relation

A property of the type page holds a link, such as `[[people/ana]]`. It is stored on one page only. The property may have a name for the other side, such as "Varieties", and then the page of Ana shows a list with this name, worked out from the index.

- An edit on the other side changes the page that owns the link. The app says which one before it saves, and a yes of that page lapses like with every edit.
- A page that moved is still found, by `keep-identity`. Until that is built, a move breaks the link as today.
- The other side shows only pages of the same space, and none from the trash.

**Rejected:** both pages store it. Two files can then disagree, and one edit costs two yeses.

## 7. A view

- It has an id and points to property ids: groups, sorts, hidden ones, their order.
- Conditions are a tree of `all`, `any` and `not`, at most four levels deep with 50 conditions, so that nobody can make the server work without end.
- **A property that is gone** makes the view say "This view asks for Stock left, which was removed", and show the rows without this condition only after a press. An empty table would be a false answer, and a full one too.
- A view is shared, or a person's own, or only in the address of the page. A person's own views are kept beside the logins, where the server keeps what a person has seen. They are a habit of one person and no knowledge of the team, so they are no facts and are in no history. They hold no page and no value but those in their conditions.
- **A view inside a page** stands there as `![[teas/Open tests]]`. The yes of the page covers the words and the question: this one view as it was. The file of views gets a new version with each change of any view, so the two versions are compared for this view alone. If the question changes, the page asks for a new look. If only rows change, it does not, and the yes says that rows are not covered.

## 8. The views of today

Format 1 is read as before: a word in a view means the property with this field. The first change by a person or an agent writes format 2, with an entry for each word that a view or a type uses. An older program refuses format 2, because it knows no such names, and says to update.

**The page of today** still speaks the words of the files. The server puts each view into these words, and joins what comes back with what is stored: a part that the person did not change stays as it is. A filter with "or", a second sort and a removed property are therefore kept, and the page says that the view asks for more than it can show. This goes when the new client reads views by their ids.

**A file that cannot be read** and names a format is never replaced by a save. The one before had no such word, so nonsense from a hand can still be replaced, as before.

**Each change is one call,** the action `collection.change` in the form of `describe-one-interface`, with `try` to learn first how many pages have the property, how many values do not fit, and how many pages have two words for it. The first change of a choice makes an entry for each value that is there, or the others would no longer be choices.

## Risks / Trade-offs

- **Two words for one thing in the files** after a rename. → The files are right for the program and odd for a reader. The property page lists both, and how many pages use which.
- **Hints get ignored.** → Then nothing is worse than today. The gate before a yes is for what must not be missing.
- **An id in a file that people edit by hand.** → If two properties have one id, the collection says so and uses neither in a view.

## Migration Plan

The shapes first, then the rules without storage, then reading, then writing. No page is written by this change at any time.

## Open Questions

- **`pattern` in a shape:** refused for now. `D-schemas-help-pages` says why, and what would bring it back.
- **A day in a filter:** if a person set the type date, a value such as "soon" still counts as later than every day, as it does today. For a number it counts as neither. It stays so, because old views promise the same rows.
