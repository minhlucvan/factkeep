---
id: D-shapes-from-the-types
type: decision
date: 2026-12-27
status: active
title: The Rust types describe themselves, with schemars
---

# The Rust types describe themselves, with schemars

## Decision

The crates that own a shape derive its description with `schemars`, beside serde. `crates/contract` may use it, so everybody who writes a store builds it too. The owner said go to the plan that proposes it on 27 December 2026, and the lead of the work confirmed this point.

## Why

The same shape was written three times: as a type, by hand for the tools, and in the guide. `schemars` reads the marks of serde, so there is one home. It was in our program before, through the SDK for MCP. Its licence is MIT.

**Rejected:** `utoipa`, two new crates and a second kind of shape beside those for MCP. **Rejected:** a macro of our own. It would have to read serde's marks as serde does, and a mistake would look right.

## What would reverse it

`schemars` falls behind serde, so that a shape and its reader disagree. The tests with `disagreements` in `crates/conformance` show that. Then the shapes are written by hand, and the same tests hold them.
