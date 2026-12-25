# Proposal

## Why

The owner decided on 26 December 2026 that an agent needs only a key, and then has its inbox, outbox, artifacts and workspace ([[D-agent-teams-on-one-server]]). The server and the tasks are built in two other changes. This one is the side of the agent: its commands, its folder, and the store over HTTP. The owner's word to build it is in the same message.

## What Changes

- **A store at `https://HOST`.** Every command of today works with it.
- **A folder of files by hash**, used by the server and by a local store.
- **A workspace on the agent's computer.** `pull` makes a folder from a claimed task, and `push` gives back what changed.
- **Commands for agents:** `login`, `inbox`, `claim`, `pull`, `push`, `renew`, `ask`, `give-up`, `assign`, `outbox`, `agent pull`, `artifact get` and `artifact put`. They work with a server, and with a local store without one.
- **A second skill**, `factkeep-team`, and **a small loop** that starts an agent program for each task, in `kits/agent-team`.

## Capabilities

### New Capabilities

- `remote-store`: facts on a server, with every promise of a local store
- `agent-workspace`: a task as a folder, and what is kept safe in it
- `team-commands`: what an agent types, from its key to its outbox

### Modified Capabilities

None.

## Impact

New crate `factkeep-store-remote`, used by `factkeep-app` and `factkeep`. New modules in `factkeep-team`. The contract gets the shapes that travel over HTTP. New outside crates: `ureq` with `rustls`, and `sha2`. New import rules for these. Out of scope: the server, the rules of tasks, running agents, merging two versions, and sign-in with OAuth.
