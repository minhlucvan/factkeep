# A harness for admin that asks its space for more

## Why

The runner starts any program that speaks the Agent Client Protocol, but its proxy lets every one of them reach only the tools at `/mcp`. The owner has an agent of their own for the seat of admin. It looks after the whole space, and needs to read what waits, the tasks and the journal, and to hand out work. The owner decided on 29 December 2026 that this agent takes the seat of admin and that only admin gets these calls: "Yes, admin only". The same day: "integrate our agent to the platform, admin now but can have many agent later".

## What Changes

- **A bundle names what its harness asks for,** as `calls` in `[harness]`. The names come from a fixed list in the contract, so a person reads them before they say yes.
- **Only `agents/admin` gets them.** Another agent with the same harness has the tools alone, as today.
- **None of these calls approves, refuses or changes settings.** `page.trash` takes a page away for everybody, until somebody brings it back. An approved one stays until a person says yes, unless a mandate allows it there.
- **A lock file can name programs by their hash.** If its name ends with `.sha256`, the runner compares the programs themselves before each start, and not only the file. The program that starts must be one of them. What that program loads by itself is not compared, so an interpreter needs a list with its scripts, and the runner cannot tell if one is missing.

## Capabilities

### New Capabilities

None

### Modified Capabilities

- `agent-wall`: what a harness can reach in its space, and how the program is held to the approved one

## Impact

- **Owner of the change:** `crates/contract` for the field and the list, `crates/core` for its check, `crates/cli` for the proxy and the program. No new crate or library
- **It needs** `run-dsh-agents`

## Known limits

- **Two of these doors do not ask yet who may read a page:** `store.history` and `tasks`. No page can be closed today, so nothing leaks. When pages can be closed, both must ask first, because admin has them.
- **That an approved page stays until a person says yes,** unless a mandate allows it there, is a rule of the server, for every agent and not only for this list. It is built as work of its own and has to be in the same release. Without it, any agent that may write can throw such a page away.

## Not in this change

- **Moving pages.** `place.move` came later, with [let-admin-prepare-and-move](../let-admin-prepare-and-move/proposal.md).
- **The first setup.** It goes on installing dsh. Another harness for an offer needs a place to download it from, and words that the owner has seen.
- **More seats with these calls.** A second one needs the word of the owner, and then one more name.
