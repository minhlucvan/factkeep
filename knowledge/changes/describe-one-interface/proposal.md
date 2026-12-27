# One described interface for everybody

## Why

The app talks to the server over 43 addresses below `/api` that nothing describes, and which can change any day. Programs use 52 others below `/v1`. The tools for agents have shapes that are written by hand a third time. So three descriptions of the same thing can come apart, and nobody outside can rely on any of them.

Two more things are missing. An answer that got lost on the way leaves a program not knowing whether its change was made. And a person has to wait behind the agents: the agents of one person can take all the places that this person has.

The owner asked for this plan on 27 December 2026, as a part of the new architecture. Building waits for their word.

## What Changes

- **One typed set of actions** for the app, the command line, the tools and other programs. The 43 addresses go away.
- **Reads can be asked again cheaply:** "nothing has changed" instead of the whole answer.
- **An action has a number.** Sent twice, it is done once.
- **Two people who change different blocks of a page are both saved.** For the same block, the second one sees both.
- **An agent suggests on an approved page.** The approved words stay in force until a person says yes.
- **Every list says whether it is complete.** A name that nobody knows gets the nearest right one as an answer.
- **The description is made from the Rust types,** for OpenAPI and for the tools. A check fails when something differs.
- **People have places in the line that no agent can take.**

## Capabilities

### New Capabilities

- `one-interface`: the described actions and reads, their numbers, answers and versions

### Modified Capabilities

- `artifacts`: blocks that are joined, and suggestions on approved pages
- `server`: places for people
- `remote-store`: a change whose answer was lost is sent again
- `mcp-over-http`: the shapes of the tools

## Impact

`crates/contract` and `crates/team` own the shapes, and `crates/server` the addresses. One crate becomes a dependency of ours that is in the program already: `schemars`, licence MIT. Nothing is downloaded. No store gets a sixth call.

It needs the identity of a page from `keep-identity`, and the properties from `describe-properties`. `save-the-index` works out the news and the index behind these addresses, and `build-the-app-on-a-client` uses them.

## Not in this change

- **More words for the tools.** Their limit of 10,000 characters stays, so agents get the new actions on the command line first.
- The libraries for TypeScript and Python, and the generated types for them.
- Typing together in one block. A key that may do only some of the actions.
