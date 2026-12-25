# Architecture

A small core decides. Everything that touches the outside world sits around it and can be replaced.

```mermaid
flowchart TD
  apps["Apps: command line, MCP server, review app, SDKs"] --> core
  apps --> stores
  stores["Stores: memory, Markdown vault, SQLite, more"] --> contract
  core["Core: pure rules"] --> contract["Contract: shapes and the store trait"]
  conformance["Conformance: one test suite"] --> contract
  stores -. tests .-> conformance
```

Arrows mean "uses". The core and the stores never use each other. An app reads from a store, asks the core, and writes back.

## Parts

| Part | Where | Now |
| --- | --- | --- |
| Contract | `crates/contract` | built |
| Core | `crates/core` | staleness, past views, review and files built |
| Conformance | `crates/conformance` | built |
| Memory store | `crates/store-memory` | built |
| Repository checks | `xtask` | built |
| Vault and SQLite stores | `crates/store-vault`, `crates/store-sqlite` | being built, 0.1 |
| App: the operations, over any store | `crates/app` | being built, 0.1 |
| Command line | `crates/cli` | being built, 0.1 |
| TypeScript and Python SDKs | bindings over the same core | planned |

A planned crate gets its folder in the change that needs it, not before.

## Rules that hold it together

- **One store contract, four calls.** Reading, reading history, listing and committing. All stores are equal: if one cannot do something, it is not in the contract. See [[D-one-store-contract]].
- **The core does no input or output.** Dates, files and models arrive as arguments. This makes the same answer possible over every store and in every language.
- **History is only added to.** See [[D-commits-add-versions]].
- **A file made from facts is never a source of them.** The core decides every byte, `crates/app/src/output.rs` writes safely, and nothing reads them back. See [[D-files-are-a-surface]].
- **An account is a wall, not a filter.** See [[D-accounts-stay-separate]].
- **The model stays outside.** The core never calls one, so its answers can be repeated.

The import rules live in `xtask/src/boundaries.rs`, and `cargo xtask check` applies them.

## Known gaps in the contract

These are left out on purpose until the change that needs them. The contract is not stable before 1.0.

- Evidence is a source and a quote. Nothing compares the quote with the source yet.
- A store has no account. Until accounts arrive, use one store per account.
