---
id: D-rust-core
type: decision
date: 2026-12-25
status: active
title: The core is written in Rust
---

# The core is written in Rust

## Decision

One Rust workspace holds the contract, core, stores and command line. TypeScript and Python get bindings to the same core, through napi-rs and PyO3, when their release comes.

| Need | Choice |
| --- | --- |
| Language | Rust 1.99.0, pinned in `rust-toolchain.toml`; edition 2024. No older version is tested |
| Data and errors | serde, thiserror |
| Tests | The built-in runner and one shared store suite |
| Repository checks | A Rust `xtask`, so contributors need no extra task runner |
| Planned for 0.1 | clap (command line), rusqlite (SQLite), pulldown-cmark (Markdown), rmcp (MCP) |

Planned libraries join in the change that first uses them.

## Why

- One core gives every language the same answers. Three separate versions would drift apart.
- A command line should be one file that starts at once.
- The owner leaned towards Rust.

## What would reverse it

The bindings cost more than a second implementation would. For example, a prebuilt package cannot be made for a common platform, or most contributors only want to work in TypeScript.
