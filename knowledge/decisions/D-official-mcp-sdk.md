---
id: D-official-mcp-sdk
type: decision
date: 2026-12-25
status: proposed
title: The MCP server uses the official Rust SDK, in a crate of its own
---

# The MCP server uses the official Rust SDK, in a crate of its own

## Decision

`factkeep-mcp` is the only crate that may use `rmcp` and `tokio`. The command `factkeep` may use `factkeep-mcp`. Every other crate stays without an async runtime.

## Why

- The protocol changed its opening in July 2026, and clients of both generations are in use. The SDK speaks both.
- It adds about forty crates, all with licences that `deny.toml` already allows. One crate keeps them away from the core, the stores and the app.
- The tools themselves are plain functions from JSON to text. If the SDK must go, only the file that carries messages changes.

## What would reverse it

The SDK falls behind the protocol, or a flaw in it stays open. Then write the few messages a server with only tools needs.
