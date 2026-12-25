# Architecture draft

Proposed on 25 December 2026. It changes three parts of [Architecture](../Architecture.md) and leaves the rest.

## The picture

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

A plugin never touches the core, the contract crate or a store. An app starts it, checks its answer, and writes the result as a proposal.

## New rules

- **Everything stored is a fact.** A new thing is a marked value, `_name`, and never a new table or a new call. Our own keys are below `sys/`. A name we do not know is refused on writing, and never stops reading. See [[D-everything-is-a-fact]].
- **The links are the pipeline.** Nothing else says in which order things are made. See [[D-links-are-the-pipeline]].
- **Files are given, not kept.** A projection writes files from stored versions, and the same versions give the same bytes. A file is never read back as a fact without a proposal. See [[D-files-are-a-surface]].
- **Proposals come in, decisions stay.** Whatever a plugin or an agent gives is `proposed` until a rule repeats it or a person accepts it. A sign-in must come before we can enforce this against a hostile agent.

## New parts

| Part | Where | Now |
| --- | --- | --- |
| Review app | `crates/review` | being built |
| Tracked files, formulas, refresh | `crates/core`, `crates/app` | being built |
| Projections | `crates/core` for the shapes, `crates/app` for the writing | proposed for 0.1 |
| Schemas | `crates/contract` for the shape, `crates/core` for the rule | proposed |
| Starting and checking plugins | `crates/app` | proposed |
| Suite for plugins | the command `plugin test`, over the same checks | proposed |
| Tasks | `crates/contract` for the shape, `crates/core` for the rule | proposed |

## A gap to add to the list

- A fact has no field that says which schema it was written under. It is not needed, because the schema of that date can be found.
