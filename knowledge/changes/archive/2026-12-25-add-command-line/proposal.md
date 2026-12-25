# Proposal

## Why

The rules and the stores exist, but nobody can use them yet. An agent needs to ask and to write from a shell, and the MCP server needs the same operations without copying them.

## What Changes

- One library, `factkeep-app`, holds every question and every change, over any store. It returns data and prints nothing.
- One command, `factkeep`, gives people and agents those operations, as short text or as JSON.
- A project names its store once, in `.factkeep.toml`.

## Capabilities

### New Capabilities

- `asking`: reading, finding, explaining and reviewing facts, in any view
- `changing-facts`: adding, setting, linking, moving and batching facts
- `command-line`: how the command finds its store, prints, fails and ends

### Modified Capabilities

None.

## Impact

`factkeep-app` and `factkeep` own the change. No new import rule and no new outside crate. Out of scope: the MCP server, accounts, a finished vault or SQLite store, and rewriting links inside Markdown text when a fact is moved.
