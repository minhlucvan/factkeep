# Architecture

A small core decides. Everything that touches the outside world sits around it and can be replaced.

```mermaid
flowchart TD
  apps["Apps: command line, MCP server, review app"] --> core
  apps --> stores
  apps -. start .-> plugins["Plugins: programs outside the repository"]
  stores["Stores: memory, vault, SQLite, more outside"] --> contract
  core["Core: pure rules"] --> contract["Contract: shapes and the store trait"]
  suites["Shared suites: stores, plugins"] -. test .-> stores
  suites -. test .-> plugins
```

Arrows mean "uses". The core and the stores never use each other. An app reads from a store, asks the core, and writes back. A plugin never touches the core, the contract crate or a store: an app starts it, checks its answer, and writes the result as a proposal.

## Parts

| Part | Where | Now |
| --- | --- | --- |
| Contract | `crates/contract` | built |
| Core | `crates/core` | staleness, past views, review, files and artifacts built |
| Conformance | `crates/conformance` | built |
| Example company | `crates/example`, an invented folder of about 300 files for tests: `cargo run -p factkeep-example -- FOLDER` | built |
| Memory store | `crates/store-memory` | built |
| Repository checks | `xtask` | built |
| Vault and SQLite stores | `crates/store-vault`, `crates/store-sqlite` | built |
| App: the operations, over any store | `crates/app` | built |
| Command line | `crates/cli` | built |
| MCP server | `crates/mcp` | built |
| Projections: facts as plain files | `crates/core` for the shapes, `crates/app` for the writing | planned, 0.1 |
| Review app | `crates/review` | built, over any store |
| Tracked files, formulas, refresh | `crates/core`, `crates/app` | being built |
| Schemas | `crates/contract` for the shape, `crates/core` for the rule | planned |
| Starting and checking plugins, and their shared suite | `crates/app`, behind the command `plugin test` | planned |
| Folder: a folder of a person in step with a space | `crates/contract` for the rule, `crates/core` for what may leave and come back, `crates/sync` for a round over a store | built |
| Teams: tasks, locks, artifacts and approvals | `crates/contract` for the shapes, `crates/core` for the rules, `crates/team` for the work over a store | built |
| TypeScript and Python SDKs | bindings over the same core | when a user needs them |

A planned crate gets its folder in the change that needs it, not before.

## Rules that hold it together

- **One store contract, five calls.** Reading, reading history, listing, committing and saying what changed. All stores are equal: if one cannot do something, it is not in the contract. See [[D-one-store-contract]].
- **The core does no input or output.** Dates, files and models arrive as arguments. This makes the same answer possible over every store and in every language.
- **History is only added to.** See [[D-commits-add-versions]].
- **A file made from facts is never a source of them.** The core decides every byte, `crates/app/src/output.rs` writes safely, and nothing reads them back. See [[D-files-are-a-surface]].
- **An account is a wall, not a filter.** See [[D-accounts-stay-separate]].
- **Everything stored is a fact.** A new thing is a marked value, `_name`, and never a new table or a new call. Our own keys are below `sys/`. A name we do not know is refused on writing, and never stops reading. See [[D-everything-is-a-fact]].
- **The links are the pipeline.** Nothing else says in which order things are made. See [[D-links-are-the-pipeline]].
- **Files are given, not kept.** A projection writes files from stored versions, and the same versions give the same bytes. A file is never read back as a fact without a proposal. See [[D-files-are-a-surface]].
- **Proposals come in, decisions stay.** Whatever a plugin or an agent gives is `proposed` until a rule repeats it or a person accepts it. A sign-in must come before we can enforce this against a hostile agent.
- **The model stays outside.** The core never calls one, so its answers can be repeated.

The import rules live in `xtask/src/boundaries.rs`, and `cargo xtask check` applies them.

## Known gaps in the contract

These are left out on purpose until the change that needs them. The contract is not stable before 1.0.

- Evidence is a source and a quote. Nothing compares the quote with the source yet.
- A store has no account. Until accounts arrive, use one store per account.
- A fact has no field that says which schema it was written under. It is not needed, because the schema of that date can be found.
