# Proposal

## Why

Agents on several computers cannot share a store in one file. The owner asked for a server where an agent needs only a key, for MCP or the command line, and then has its inbox, outbox, artifacts and workspace ([D-agent-teams-on-one-server](../../../decisions/D-agent-teams-on-one-server.md)).

## What Changes

- `factkeep server` with `init`, `run`, `backup`, `workspace add`, `key add`, `key list` and `key end`.
- One server for many workspaces. Each has its own store and its own files. A key opens exactly one of them, with one name and one role.
- The four calls of the store contract over HTTP, files by their hash, and the calls of a team.
- MCP over HTTP with the same key: the tools for facts, and a few for the tasks of a team.
- People sign in with their key at `/`. The page itself is another change.

## Capabilities

### New Capabilities

- `server`: keys, rights, workspaces, files, limits, backup and stopping.
- `mcp-over-http`: the tools of a team for an agent that has only a key.

### Modified Capabilities

- `store`: its requests, answers and refusals have one form as JSON.

## Impact

New crate `crates/server`. `crates/contract` gets the shapes for a store over a wire, `crates/mcp` can be used from another way in, and `crates/cli` gets one command. New outside crates: `axum`, `hyper`, `hyper-util` and `tokio-util` for HTTP, `sha2` for keys and files, `getrandom` for keys, and `rustix` to raise the limit of open files, because each client is one. The reasons are in the import rules.
