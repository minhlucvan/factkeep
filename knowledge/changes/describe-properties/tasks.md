# Tasks

The owner said go on 27 December 2026. Each task is one sitting: the failing test first, breaks on purpose, then green. The runs go into `verification.md`. The files of a task are named, so that two tasks at the same time never write the same one.

**Order:** 1 → 2 (its three parts at the same time) → 3 → 4 and 5 at the same time → 6. It can run beside `keep-identity`. The places where both write a file are named.

## 1. The shapes

- [x] 1.1 Properties, choices, types, and views with their tree of conditions as format 2. Format 1 is read. Files: `crates/contract/src/collection.rs`, new `crates/contract/src/property.rs`. `cargo test -p factkeep-contract`
- [ ] 1.2 The rule of a place, with the allowed words of JSON Schema. Files: new `crates/contract/src/rules.rs`, `crates/contract/src/lib.rs`. After 1.1 of `keep-identity`, which writes `lib.rs` too. `cargo test -p factkeep-contract`

## 2. The rules without storage

- [x] 2.1 A field of a page to its property: the word, older words, two words at once, missing, empty, unfit. Files: `crates/core/src/fields.rs`, `crates/core/src/fields/`. `cargo test -p factkeep-core`
- [x] 2.2 Conditions, several sorts, a property that is gone. Format 1 gives the same rows as today, over a large set. Files: `crates/core/src/{collections,plain}.rs`. `cargo test -p factkeep-core`
- [x] 2.3 Hints with the nearest word, and whether a value fits a shape. Files: new `crates/core/src/{hints,nearest,shape}.rs`. `nearest` is also what 3.4 of `describe-one-interface` needs. `cargo test -p factkeep-core`

## 3. Reading and writing a collection

- [x] 3.1 **Condition:** the first failing test is a save on a file of format 2. The server of today shows the plain view for such a file, and a save there replaces it, with all its properties. Nothing may write format 2 before this test is green. Then: read by property, rename, change of a type and of a choice with a try first, format 2 with the first change. Files: `crates/server/src/collection.rs`, new `crates/server/src/properties.rs`. Also `crates/review/src/view.rs`, which read the old format to know that views wait for no yes. The change is an action: `crates/server/src/api/actions/collections.rs`, `crates/team/src/shapes/collections.rs`. `cargo test -p factkeep-server`
- [ ] 3.2 Hints with every save of a page. Files: `crates/server/src/editor.rs`, `crates/team/src/pushing.rs`. After 7.1 and 7.2 of `keep-identity`. `cargo test -p factkeep-server -p factkeep-team`
- [ ] 3.3 A person's own views beside the logins. Files: `crates/server/src/keys.rs`, new `crates/server/src/views.rs`. `cargo test -p factkeep-server`

## 4. Walls

- [ ] 4.1 A strict place, over every way in, with the version of the rule in the commit. Files: `crates/app/src/{change,load}.rs`, `crates/team/src/writing.rs`. After 5.1 of `keep-identity`. `cargo test -p factkeep-app -p factkeep-team`
- [ ] 4.2 What a yes waits for. Files: `crates/review/src/act.rs`, `crates/team/src/reviewing.rs`. After 6.1 of `keep-identity`. `cargo test -p factkeep-review -p factkeep-team`
- [ ] 4.3 `check` lists what does not fit. Files: `crates/app/src/ask.rs`, `docs/commands.md`. `cargo test -p factkeep-app`

## 5. Relations and views in a page

- [ ] 5.1 The other side of a relation, and an edit from there. It reads from the index of `save-the-index`, and waits for it. File: new `crates/server/src/relations.rs`. `cargo test -p factkeep-server`
- [ ] 5.2 A view inside a page, and what the yes covers. Files: `crates/core/src/editing/links.rs`, `crates/server/src/holds.rs`. After 7.2 of `keep-identity`. `cargo test -p factkeep-core -p factkeep-server`

## 6. Prove it

- [ ] 6.1 Attacks: an agent opens a wall, a choice that is an order, a view without end, a view in an address for another space. The same page over the app, the command line and MCP gives the same hints. `cargo xtask verify`
- [ ] 6.2 Before and after with the benchmark of `measure-every-step`: a table of 5,000 and 20,000 pages with format 1 and with format 2
- [ ] 6.3 Words in the [Glossary](../../Glossary.md), and the state of the decision notes

## What the owner decides

1. **A schema no longer refuses a page.** This changes a decision of 25 December. Recommended.
2. **A rename changes what people read, and not the word in the files.** The word in the files is a second step. Recommended, because it changes no page.
3. **Walls and gates need the yes of a person.** Recommended. Views do not.
4. **A person's own views are not in the history of the space.** Recommended.
