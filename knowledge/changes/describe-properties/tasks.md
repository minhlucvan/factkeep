# Tasks

The owner said go on 27 December 2026. Each task is one sitting: the failing test first, breaks on purpose, then green. The runs go into `verification.md`. The files of a task are named, so that two tasks at the same time never write the same one.

**Order:** 1 → 2 (its three parts at the same time) → 3 → 4 and 5 at the same time → 6. **Parts 7 to 10 came on 27 December and stand before 6,** which proves all of it. What is still open runs beside `keep-one-tree`:

| Its parts | What of this plan |
| --- | --- |
| 1, the contract | 1.2, 7, 8. Pure rules, no store. They wait for nothing |
| 2 and 3, the stores and the ids | 3.3. Nothing else, because the same files change there |
| 4 to 7, after gate A | 3.2, 4, 5, 9 |
| The app | 10, then 6 |

"After `keep-identity`" in a task now means after the part of `keep-one-tree` that writes the same file. The design says in 13 who writes which. What the open tasks of before do more is marked with **Types:**.

## 1. The shapes

- [x] 1.1 Properties, choices, types, and views with their tree of conditions as format 2. Format 1 is read. Files: `crates/contract/src/collection.rs`, new `crates/contract/src/property.rs`. `cargo test -p factkeep-contract`
- [x] 1.2 The rule of a place, with the allowed words of JSON Schema. Files: new `crates/contract/src/rules.rs`, `crates/contract/src/lib.rs`. After 1.1 of `keep-identity`, which writes `lib.rs` too. **Types:** the same shape stands beside a type, there only with `before_yes`. `facts` beside a type is refused by name, because a type is no wall. Which version of a rule counts is one pure function: the newest with a yes, whatever moved above it. Failing test first: a rule in a place that went into the handbook. File: new `crates/core/src/gates.rs`. `cargo test -p factkeep-contract -p factkeep-core`

## 2. The rules without storage

- [x] 2.1 A field of a page to its property: the word, older words, two words at once, missing, empty, unfit. Files: `crates/core/src/fields.rs`, `crates/core/src/fields/`. `cargo test -p factkeep-core`
- [x] 2.2 Conditions, several sorts, a property that is gone. Format 1 gives the same rows as today, over a large set. Files: `crates/core/src/{collections,plain}.rs`. `cargo test -p factkeep-core`
- [x] 2.3 Hints with the nearest word, and whether a value fits a shape. Files: new `crates/core/src/{hints,nearest,shape}.rs`. `nearest` is also what 3.4 of `describe-one-interface` needs. `cargo test -p factkeep-core`

## 3. Reading and writing a collection

- [x] 3.1 **Condition:** the first failing test is a save on a file of format 2. The server of today shows the plain view for such a file, and a save there replaces it, with all its properties. Nothing may write format 2 before this test is green. Then: read by property, rename, change of a type and of a choice with a try first, format 2 with the first change. Files: `crates/server/src/collection.rs`, new `crates/server/src/properties.rs`. Also `crates/review/src/view.rs`, which read the old format to know that views wait for no yes. The change is an action: `crates/server/src/api/actions/collections.rs`, `crates/team/src/shapes/collections.rs`. `cargo test -p factkeep-server`
- [ ] 3.2 Hints with every save of a page. Files: `crates/server/src/editor.rs`, `crates/team/src/pushing.rs`. After 7.1 and 7.2 of `keep-identity`. **Types:** it uses the properties of 9.1 from the start, so that no save is built twice. Do 9.1 first. The command line and MCP get the same hints, also over a store without a server: `crates/app/src/change.rs`, `crates/mcp/src/shown.rs`. `cargo test -p factkeep-server -p factkeep-team -p factkeep-app`
- [ ] 3.3 A person's own views beside the logins. Files: `crates/server/src/keys.rs`, new `crates/server/src/views.rs`. `cargo test -p factkeep-server`

## 4. Walls

- [ ] 4.1 A strict place, over every way in, with the version of the rule in the commit. Files: `crates/app/src/{change,load}.rs`, `crates/team/src/writing.rs`. After 5.1 of `keep-identity`. A move of a fact into the place is asked too, in `crates/team/src/moving.rs`, after 3.4 of `keep-one-tree`. `cargo test -p factkeep-app -p factkeep-team`
- [ ] 4.2 What a yes waits for. Files: `crates/review/src/act.rs`, `crates/team/src/reviewing.rs`. After 6.1 of `keep-identity`. **Types:** the rule of the type and the one of the folder both count, and the refusal says which asks for what. A gate reads a property as a person approved it. Failing test first: an agent gives the property one more word. `cargo test -p factkeep-review -p factkeep-team`
- [ ] 4.3 `check` lists what does not fit. Files: `crates/app/src/ask.rs`, `docs/commands.md`. **Types:** also pages that do not fit their type, ties that do not agree, and values that two pages have although they must not. `cargo test -p factkeep-app`

## 5. Relations and views in a page

- [ ] 5.1 The other side of a relation, and an edit from there. It reads from the index of `save-the-index`, and waits for it. **Types:** the index has no links from front matter today, so it waits for 9.4. A page of another type is left out by `to`. File: new `crates/server/src/relations.rs`. `cargo test -p factkeep-server`
- [ ] 5.2 A view inside a page, and what the yes covers. Files: `crates/core/src/editing/links.rs`, `crates/server/src/holds.rs`. After 7.2 of `keep-identity`. **Types:** also a view of a type. `cargo test -p factkeep-core -p factkeep-server`

## 7. Types, the rules without storage

- [x] 7.1 The shapes: `gives` in a collection, and `means`, `to`, `unit`, `min`, `max`, `only_one` in a property. A reference to a type. Two properties with one meaning, or a meaning that does not fit the kind, are a clash. Failing test first: a file of today reads as before, and each new word there and back. Files: `crates/contract/src/{property,collection}.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`
- [x] 7.2 Which type a page has: the four lines of the design. What an address means comes in as an argument. Failing test first: each line, and that a type in the trash does not hand its pages to the folder. Files: new `crates/contract/src/types.rs`, new `crates/core/src/types.rs`. `cargo test -p factkeep-core types`
- [x] 7.3 The properties of a page from its type and its folder, and the columns of a folder that gives a type. Failing test first: a view of the folder has the same rows before and after. Files: `crates/core/src/types.rs`, `crates/core/src/collections.rs`. `cargo test -p factkeep-core`
- [x] 7.4 Hints for units, limits, `1,50`, `1.500`, a page of another type, a word that a vault reads for itself, and the value that another page has. That page comes in as an argument. Failing test first: one for each hint, and a page without a type that gets none. Files: `crates/core/src/hints.rs`, new `crates/core/src/numbers.rs`. `cargo test -p factkeep-core hints`
- [x] 7.5 What changes for types and gates if pages move or a type goes away: numbers, and no writing. It works from the folders alone and gives one answer for all pages without a word of their own. Who has a word of its own comes in as an argument, from the lines in memory, so a move of 10,000 pages reads none. Failing test first: a page with a word of its own is not counted. File: `crates/core/src/types.rs`. `cargo test -p factkeep-core types`
- [x] 7.6 What a value says, by two descriptions: which values say something else. Both the refusal for agents and "approved as" use this one function. Failing test first: each part of what a value says is changed alone, and each thing that an agent may add changes none. A random description against a slow comparison of all values. File: new `crates/core/src/readings.rs`. `cargo test -p factkeep-core readings`
- [x] 7.7 What of a description no person approved: from the approved version and the newest one. Failing test first: a choice and a meaning that came later. File: `crates/core/src/readings.rs`. `cargo test -p factkeep-core readings`

## 8. Values in the text, the rules without storage

- [x] 8.1 Numbers as people write them: read in every way, compare digit by digit, write in the same way. Failing test first: the cases and the 100,000 random numbers of the model. File: `crates/core/src/numbers.rs`. `cargo test -p factkeep-core numbers`
- [x] 8.2 The ties of a page with their places, and whether they agree. Failing test first: heading, list, table, quote, bold words, code, HTML, a heading with the same name, an older word, two words for one property. Files: new `crates/core/src/ties.rs`, `crates/core/src/editing/links.rs`. `cargo test -p factkeep-core ties`
- [x] 8.3 One change for the property and its ties, and the names of those that stay. Failing test first: every other byte is as before, over random pages. Files: `crates/core/src/ties.rs`, `crates/core/src/fields.rs`. `cargo test -p factkeep-core ties`

## 11. How a page looks, the rules without storage

Added on 27 December. 11.1 comes first, because the app needs it for the side.

- [x] 11.1 Sign, colour and cover: the lists, which fields are for the look, which columns go, and writing them. Failing test first: the tulips. Files: new `crates/contract/src/face.rs`, new `crates/core/src/face.rs`. `cargo test -p factkeep-contract -p factkeep-core`
- [x] 11.2 The order of the pages below a page: `pages` in the collection, the order, and one move in it. Failing test first: a file with words that are no id. Files: `crates/contract/src/collection.rs`, new `crates/core/src/order.rs`. `cargo test -p factkeep-contract -p factkeep-core`
- [x] 11.3 Boxes: the mark is kept, and `boxed` there and back. Failing test first: a change in a box that needs the careful way of writing, and random pages with boxes. Files: `crates/core/src/editing/{read,write}.rs`, new `crates/core/src/editing/boxes.rs`. `cargo test -p factkeep-core editing`
- [x] 11.4 A tie to another page, judged from what is given. The lead approved section 15 on 2026-12-28, with three additions that are in it. Failing test first: each line of the table that is a pure rule. Files: `crates/core/src/{ties,ties/others,editing/links}.rs`. `cargo test -p factkeep-core ties`

## 12. How a page looks, in the server

After the joined base, by the session named.

- [x] 12.1 The look in the lists and on the page, and no column and no property for it. By the session of the app. The one list for the side has the look of each page, so that the app asks for no page to draw it. Files: `crates/server/src/{listing,editor,collection}.rs`, `docs/openapi.json`. A guard compares the signs of the app with those of the contract
- [x] 12.2 The order in the answer for the side, and the action that puts a page after another one. Files: `crates/team/src/shapes/collections.rs`, `crates/server/src/{listing,properties}.rs`, `docs/openapi.json`. `cargo test -p factkeep --test server`
- [ ] 12.3 Boxes in the document of the editor, together with the editor that shows them, by the session of the editor. Files: `crates/review/src/editor.rs`, `crates/server/web`
- [ ] 12.4 Ties to other pages in each way in, after 9.1, 9.4 and the rights of `keep-one-tree` (5.1). Failing test first: the reader without a right, byte for byte, and a proposed value that is never shown as the approved one. Files: `crates/server/src/{listing,holds,editor}.rs`, `crates/mcp/src/shown.rs`, `crates/cli/src/show.rs`, `crates/cli/tests/server/ties.rs`

## 13. How a page is shown, and Today

- [ ] 13.1 `page` in a collection: font, width, small text, lock. Failing test first: a file of today reads as before. Files: `crates/contract/src/collection.rs`, `crates/contract/tests/shapes.rs`. `cargo test -p factkeep-contract`
- [ ] 13.2 The action for one of them, and the rule for agents where every write passes. Failing test first: an agent with each way of writing, and two people at once. Files: `crates/team/src/{writing.rs,shapes/collections.rs}`, `crates/server/src/{properties,editor}.rs`, `docs/openapi.json`, `crates/cli/tests/server/looks.rs`. `cargo test -p factkeep --test server looks::`
- [ ] 13.3 The page behind Today. Failing test first: each attack of the table, and all lists, numbers and news before and after byte for byte. Files: `crates/contract/src/reserved.rs` (with the session of `keep-one-tree`), new `crates/team/src/today.rs`, `crates/server/src/{editor,faces,favourites,listing}.rs`, `docs/openapi.json`, new `crates/cli/tests/server/todays.rs`. `cargo test -p factkeep --test server todays::`

## 15. Views of the other lists, a new property, and "Undo"

By the word of the lead, after 13 and before 14.

- [ ] 15.1 `add` in a change of a collection. Failing test first: a word that is there, and one of before. A test for a board without groups. Files: `crates/team/src/shapes/collections.rs`, `crates/server/src/properties.rs`, `docs/openapi.json`, `crates/cli/tests/server/collections.rs`. `cargo test -p factkeep --test server collections::`
- [ ] 15.2 `was` and `back` for what was seen. Failing test first: a page that was opened in between. Files: `crates/team/src/shapes/*.rs`, `crates/server/src/day.rs`, `docs/openapi.json`, `crates/cli/tests/server/day.rs`. `cargo test -p factkeep --test server day::`
- [ ] 15.3 The three places, and the words of their columns. Failing test first: each thing that is no view, by each way to write, and all lists and news before and after. Files: `crates/contract/src/reserved.rs`, new `crates/contract/src/listed.rs`, `crates/server/src/{properties,collection}.rs`, `docs/openapi.json`, new `crates/cli/tests/server/kept_views.rs`. `cargo test -p factkeep --test server kept_views::`
- [ ] 15.4 Who changed a value or a tick, when, and what it was: a plan first, with the cost for a table of 5,000 pages
- [ ] 15.5 A new choice with its first page: `add` in `page.set`, one commit for the page and the views. The lead said yes on 28 December 2026. If someone else added the same choice meanwhile, that one is taken. Failing test first: a value that was changed in between, and two people with the same word. Files: `crates/team/src/shapes/pages.rs`, `crates/server/src/{collection,properties}.rs`, `docs/openapi.json`, `crates/cli/tests/server/collections.rs`. `cargo test -p factkeep --test server collections::`

## 14. One form for everything in a text

- [ ] 14.1 `form`: which one a box is, and that none hides a word. The list of live parts. Failing test first: the four places where a word could hide, each also with what looks empty, and random boxes, in which each word of the text is in what is shown. Files: new `crates/contract/src/live.rs`, `crates/core/src/editing/boxes.rs`. `cargo test -p factkeep-core editing`
- [ ] 14.2 Underlined words. Failing test first: only the bold word is different, over random paragraphs. Files: `crates/core/src/editing/{read,write}.rs`. `cargo test -p factkeep-core editing`
- [ ] 14.3 Joining inside a box. Failing test first: left and right column. Then random pages and edits of two people: no word of either is lost. The cases that the editor reads too. Files: `crates/core/src/editing/join.rs`, new `crates/core/tests/{joining.rs,joining.json}`. `cargo test -p factkeep-core editing`
- [ ] 14.4 The document of the editor, with 12.3, by its session. Files: `crates/review/src/editor.rs`, `web/`
- [ ] 14.5 Questions: the number, and when an answer is drawn. Files: `crates/team/src/under.rs`, `crates/server/src/{asking,editor}.rs`, `docs/openapi.json`. `cargo test -p factkeep --test server`
- [ ] 14.6 What a page says about its yes, and the line behind the text for agents. Failing test first: an order in the journal that no way in shows. Files: `crates/server/src/{holds,editor}.rs`, `crates/mcp/src/shown.rs`, `crates/cli/src/show.rs`. `cargo test -p factkeep --test server`

## 9. Types in a space

After gate A of `keep-one-tree`.

- [ ] 9.1 The type of a page and its properties from the store, now and as of a date, for each way in. Failing test first: a type of June does not show in March, also "public by". Files: new `crates/app/src/types.rs`, `crates/server/src/properties.rs`. `cargo test -p factkeep-app -p factkeep-server`
- [ ] 9.2 The changes: what a folder gives, meaning, relation, unit, limits, the only one. Each with a try. An agent adds, and changes nothing that pages say (7.6), also not by the calls of a store, by a type for a word that is there, or by a move of an approved page. A person who puts the properties or the rules into the trash sees first how many pages it is about; `keep-one-tree` refuses agents in its 3.4. This is new for folders too, so a test of today in which an agent renames is changed with its reason. A new type says how many pages have its word. Failing test first: the attack by the calls of a store. Files: `crates/team/src/shapes/collections.rs`, `crates/team/src/writing.rs`, `crates/server/src/api/actions/collections.rs`, `crates/server/src/properties.rs`, `docs/openapi.json`, `crates/cli/tests/server/types.rs`. `cargo test -p factkeep --test server types::`
- [ ] 9.3 A change of a property brings its ties along, in every way that sets a value. A whole text stays as sent. Failing test first: two people at once. Files: `crates/server/src/{collection,editor}.rs`, `crates/team/src/pushing.rs`, `crates/cli/tests/server/ties.rs`. `cargo test -p factkeep --test server ties::`
- [ ] 9.4 A line for each value in the index, by the session that owns the index. **First measure** views and "what comes next" over the lines in memory against a table, with 50,000 pages. If memory is as fast, the table is only for relations and `only_one`. Failing test first: an index that followed and a new one give the same. Files: `crates/server/src/index/{schema.sql,derive.rs,take.rs,same.rs}`, new `crates/server/src/index/values.rs`. `cargo test -p factkeep-server index::`
- [ ] 9.5 Rows of a type, what comes next, the other side with `to`, and the only one. Over MCP the rows go into `find` if the tools stay below 10,000 characters. If not, stop and report. Failing test first: a page from elsewhere is there, one in the trash is not. Files: `crates/server/src/collection.rs`, `crates/server/src/api/reads/lists.rs`, `crates/server/src/relations.rs`, `crates/mcp/src/{calls,tools}.rs`, `docs/openapi.json`. `cargo test -p factkeep --test server types:: tools::`
- [ ] 9.6 A yes that reads differently now, and the type beside the yes. `reads_differently` for one page in HTTP, MCP, on the command line and in the app, and the mark in lists and rows. `described` in the same answers. One yes for the words and the properties of a type. Failing test first: euros become dollars, read in each way, and as of the day of the yes. After 3.2 and 1.5 of `keep-one-tree`. Files: `crates/app/src/{types,load}.rs`, `crates/server/src/{holds,collection}.rs`, `crates/server/src/api/reads/{lists,named}.rs`, `crates/mcp/src/shown.rs`, `crates/cli/src/show.rs`, `crates/review/src/{act,view}.rs`, `docs/openapi.json`. `cargo test -p factkeep-server -p factkeep-review -p factkeep`
- [ ] 9.7 The six types to take, in one commit, and what a move says before about types and gates. An agent makes no move that brings an approved page past a gate. Failing test first: that attack, and that none of the words of the six is one that a vault reads. Files: new `crates/core/src/ready_types.rs`, `crates/server/src/api/actions/collections.rs`, `crates/team/src/moving.rs` (after 3.4 of `keep-one-tree`). `cargo test -p factkeep-core -p factkeep-team`

## 10. What people see

By the session of the app. Each with a walk, and a picture beside the design.

- [ ] 10.1 A page of a type: the properties above the text, empty ones folded away, a short list to pick from, hints as one quiet line. No form. `crates/server/web`
- [ ] 10.2 The page of a type with its properties and views. A new type begins with words, and an agent proposes the properties. `crates/server/web`
- [ ] 10.3 Ties in the editor: they read as words, show their property when touched, and offer both ways if they do not agree. `crates/server/web`
- [ ] 10.4 "What comes next" on Today, and what a move does to types, before it happens. `crates/server/web`

## 6. Prove it

- [ ] 6.1 Attacks: an agent opens a wall, a choice that is an order, a view without end, a view in an address for another space. The same page over the app, the command line and MCP gives the same hints. **Types:** an order hidden in the words, a property and a choice of a type; an agent that renames, throws away or takes over a type, changes what pages say in each way of 7.6, goes around a gate by the description, moves a place away with its rule and begins it anew, or leaves a gate by another `type`. Random pages, types and edits: no edit of a type changes a byte of a page, and a property and its ties agree after each change. Each rule of the design is broken once on purpose. Files: `crates/cli/tests/server/{attacks,types}.rs`. `cargo xtask verify`
- [ ] 6.2 Before and after with the benchmark of `measure-every-step`: a table of 5,000, 20,000 and 50,000 pages with format 1 and with format 2, and of a type. A save of a page with and without a type, because it reads more now. The lists where the unit of every page changed after its yes
- [ ] 6.3 Words in the [Glossary](../../Glossary.md): type, tie, and kind of value, and the state of the decision notes

## What the owner decides

1. **A schema no longer refuses a page.** This changes a decision of 25 December. Recommended.
2. **A rename changes what people read, and not the word in the files.** The word in the files is a second step. Recommended, because it changes no page.
3. **Walls and gates need the yes of a person.** Recommended. Views do not.
4. **A person's own views are not in the history of the space.** Recommended.

New with the types. The lead said yes to 5, 6 and 7 on 27 December:

5. **A gate of a type is no wall against an agent,** because an agent can write another word into `type`. The person sees it beside the yes. The gate of a folder holds. Recommended.
6. **A new unit or another word for a property costs no yes,** and the page says what was approved and what it reads now. An agent cannot make such a change. Recommended, because it follows from 2.
7. **A page at `types/…` that is there today becomes a type.** Recommended. It changes nothing in other pages, unless they say its name in `type`.

## 18. The words of all nine tools, as a whole

By the word of the lead, after the join that brings `map`. The limit of 10,000 characters stays, and `the_tools_are_short` holds it.

- [ ] 18.1 One table: how many characters each tool has now, how many it may have, and what is free. With room for a start from a page in `playbook` and for `send_back` in `hold`. If it does not fit, first shorten what a schema says twice. Ask the lead before a tool loses a sentence. File: `verification.md`
- [ ] 18.2 The words after that table. Meaning goes before room: `hold` says again that `give_up` is for another to try. Look again at all that `map` shortened. A test names the tool that is over its share. Files: `crates/server/src/tools.rs`, `crates/cli/tests/server/tools.rs`. `cargo test -p factkeep --test server tools::`
