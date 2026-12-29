# A kind of pages is a page

## Why

The owner wants the business in the app as in Notion or Airtable: what each kind of page has, what is allowed, and what leads to what. Today a folder can describe its properties, and `describe-properties` planned types at `types/NAME`. `crates/core` can read them, but no way in uses them. The owner approved the design of kinds on 29 December 2026.

## What Changes

- **A kind is the type that was planned.** It is the page `types/variety` with its properties beside it, so it has versions, a yes, comments and rights. People read "kind".
- **Six kinds come with Factkeep:** Task, Project, Decision, Meeting, Policy and Mandate. They stand in no space until somebody changes one. What Factkeep needs of them has a lock.
- **One rule in `core` checks a value at every way in:** a choice, a number between two others, a day, the kind of the page that it leads to, and what is needed. **Only a value that is new is refused.** One that is there stays and is marked.
- **Several places can use one kind,** and a page can say its kind itself.
- **The other end:** a supplier lists its varieties, and nobody writes them there.
- **Ready-made sets** add kinds and nothing else. One step takes them back.
- `GET /v1/kinds`, and the actions `kind.make`, `kind.change`, `kind.take_set`, `kind.put_back` and `page.begin`. `collection.change` can add a property and say what is allowed.

## Capabilities

### New Capabilities

- `page-kinds`: which kinds there are, where one stands, what a page has by its kind, the other end, and sets
- `kind-values`: which values are taken and which are refused, at every way in

### Modified Capabilities

None that is a spec already. `describe-properties` is still open and says that a save never fails for a property. **For a kind this change decides otherwise,** on the word of the owner: "a value that does not fit is not taken". For a folder without a kind it goes on as written there, with hints.

## Impact

- **Owner of the change:** `crates/contract` has the words, `crates/core` the rule, `crates/team` asks it before every write, and `crates/server` has the addresses.
- A file with what only a kind has gets the format 3. All others keep the format 2, so 0.1 goes on reading them.

## Not in this change

- What a kind does: `let-a-kind-act`.
- Kinds that a plugin brings along. A kind can say that it came from one, and no plugin has any yet.
- The gate before a yes and strict places of `describe-properties`.
