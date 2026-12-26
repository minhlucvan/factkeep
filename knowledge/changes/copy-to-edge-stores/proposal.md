# One ledger on the server, with copies in many stores

## Why

The owner asked on 26 December 2026 for one ledger on the server and many stores at its edge, from a database to S3 and Git.

Today a store is either the ledger or nothing. A server keeps its facts in SQLite only. A vault in Git works, but alone: nothing carries the facts of a server into it. So a team that has its knowledge in a Git repository, a database or a bucket must choose between that place and the server.

The owner accepted this plan on the same day: Git and SQLite are built after the two changes named under Impact.

## What Changes

- **The server keeps the only ledger.** Tasks, locks, rights and approvals are decided there and nowhere else.
- **An edge is a store that holds a copy of one scope.** It has every version, with the same number, writer and sources, and the decisions of people about them. Dates are the same too, but Git keeps only whole seconds, so there a date can be up to a second later. If the server is away, the edge still answers.
- **One command fills any edge:** `factkeep edge`. It reads the server with a key that may only read, and writes to a store by its address. It goes on where it stopped.
- **Git and SQLite work first,** because both stores exist. A Git edge is a folder of Markdown notes on a branch that only this command writes, and it can push that branch.
- **S3, Postgres and others follow as stores of their own.** Each passes the shared suite, and is then an edge without another line in this command.
- **Nothing written at an edge is lost or taken over silently.** The command stops and names it.

## Capabilities

### New Capabilities

- `edge-stores`: copies of a scope of the ledger in other stores

### Modified Capabilities

- `vault-store`: takes back its own write if the program was killed in the middle of it. Without this, a killed copy could not go on. The contract of a store stays as it is

## Impact

- **Owner of the change:** `crates/app`, over the calls that every store has. Then `cli`. The place of the copy's progress is a reserved key in `crates/contract`
- No change to the server, no new crate and no new dependency
- Built after `give-tasks-a-scope` and `give-agents-a-login`, because all of them change the command line. The trial, task 1.1, needs neither and can run before

## Not in this change

- **The way back from Git.** A person edits notes on a branch of their own, and a command proposes the difference to the server. It is the next change, because approval and conflicts need their own scenarios
- **S3 and Postgres.** S3 is the next store, as the [roadmap](../../Roadmap.md) describes it. Its suite runs against a local server that speaks S3, and one run needs a bucket from the owner. Postgres follows when a team names its database
- **Another ledger under the server.** It stays SQLite until its limit is measured: [[D-agent-teams-on-one-server]]
- **Large files.** The edge has their hash and size, not their content. S3 is the right home for them
