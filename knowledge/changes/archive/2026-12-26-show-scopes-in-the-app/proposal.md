# The app shows where work belongs

## Why

A task can have a scope, and a claim fixes the pages that say how work is done there. The app shows neither. So a person cannot see which rules an agent had, or that a rule was not approved when the agent followed it. The board cannot be narrowed to one scope, although the server can already do that.

One thing goes wrong today: "Ask for it again" makes the new task without the scope of the old one. Its agent then may write anywhere.

## What Changes

- **The board** names the scope of each task and can be narrowed to one scope and all below it. The address says so.
- **A task** names its scope and each page that applied at its last claim: the exact version, and whether it was approved at that time.
- **The Markdown** of both says the same.
- **The form for a new task** has a field for the scope. "Ask for it again" fills it in.

## Capabilities

### Modified Capabilities

- `team-app`: the scope on the board, on a task and in the form
- `agent-pages`: the same in the texts. This capability comes with `let-agents-read-the-pages`, which must be archived first

## Impact

`crates/server` owns the page and its texts. `crates/team` gives the names of the scopes with the board, as it does for agents and askers. No new route, crate, dependency or import rule, and no change to what is stored.

## Not in this change

- Writing or approving a page of a scope in a view of its own. It is an ordinary artifact and has a page already.
- A view of a scope with its pages, artifacts and tasks together.
