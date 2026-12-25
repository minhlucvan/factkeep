---
id: D-small-core-many-outside
type: decision
date: 2026-12-25
status: active
title: A small core, and most contributions outside it
---

# A small core, and most contributions outside it

## Decision

The owner accepted this on 25 December 2026.

One person decides today, and reading changes is the scarce thing, not writing them. So most people should be able to build **without asking us**.

| Inside this repository | Outside, in anyone's repository |
| --- | --- |
| Contract, core, app, command line, MCP server, review app | Plugins of every kind |
| The shared suites for stores and plugins | Other stores, which run the suite in their own tests |
| Three stores: memory, vault, SQLite | Connectors, kits, templates, integrations |
| One example of each plugin kind, once that kind exists | SDKs for more languages |

Something moves inside only if the core cannot be tested without it, and someone looks after it.

## What we promise not to break

| Layer | Promise |
| --- | --- |
| Stored data | Every later version reads what a released version wrote. This holds from 0.1 |
| Store contract and plugin protocol | Before 1.0 a break is allowed, with a new number and a note in the changelog. From 1.0 only in a major version |
| JSON output and MCP tools | New fields may come. A field goes only after one release that warns |
| Words printed for people, Rust types inside a crate | No promise |

## How a proposal is decided

1. **An issue** says what goes wrong today, and for whom. A bug needs only a failing test.
2. **A proposal** in `knowledge/changes`, if it changes a promise. It says what it would cost not to do it.
3. **The owner decides,** in writing, with the reason. A no becomes a declined question, so that nobody must ask again.
4. **Silence is not a yes.** We promise no answer time while there is one owner.

When three people have each had several changes merged, the owner asks them to review in one area each. A second person who may merge comes before any committee. We write no rules for a size we do not have.

## Quality rules

`cargo xtask verify` is the bar for people and agents. One change, one purpose. Whoever sends a change made by an agent has read it, and answers for it. A new outside crate in the core needs a reason in the proposal.

## Names

`knowstrata-store-…` for a store, `knowstrata-plugin-…` for a plugin. Anyone may use these. "Official" is only what is in this repository. A store or plugin may say that it passes the shared suite if its own CI shows it, with the version of the suite.

## First tasks for newcomers

Each is small, needs no knowledge of the core, and has a clear end:

1. Run the shared suite on a Linux system, and report or repair what fails.
2. Do the same on Windows without WSL.
3. Follow [Existing notes](../../docs/existing-notes.md) with an old vault of your own, and report where it stops you.
4. Improve one error message that did not tell you what to do next.
5. Write settings for one well-known kind of notes, with an invented example.
6. Add a case to the abuse list in `evals/abuse.py`.
7. When the plugin test exists: write a processor for one kind of document that you use.

## Before the repository is public

- The licence is confirmed: [[Q-licence-before-contributors]].
- There is a code of conduct with an address where a person answers.
- The seven tasks above are issues.

## What would reverse it

Good plugins break again and again because the protocol moves. Then bring the most used ones inside until it is still.
