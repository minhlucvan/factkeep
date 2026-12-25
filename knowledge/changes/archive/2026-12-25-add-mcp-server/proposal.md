# Proposal

## Why

Agents reach their tools through the Model Context Protocol (MCP). An agent that has never seen Factkeep must do useful work from the tool descriptions alone, and one that is given a past date must not be able to look beyond it.

## What Changes

- `factkeep serve --mcp` offers the operations of `factkeep-app` as six tools over standard input and output.
- With `--as-of` or `--public-by` it offers only the five that read, and every answer keeps to that date.
- Answers are short, say what was left out, and carry the version that a later write must name.

## Capabilities

### New Capabilities

- `mcp-server`: the tools agents get, what their answers and errors hold, and how the server behaves among many clients

### Modified Capabilities

None.

## Impact

A new crate, `factkeep-mcp`, owns the change. `factkeep` gets the command `serve`. New import rules: `factkeep` may use `factkeep-mcp`, and only `factkeep-mcp` may use the MCP SDK `rmcp` and `tokio`. Their licences are all allowed already.

Out of scope: serving over HTTP, accounts, a person's approval, moving a fact to a new key, and rebuilding the lists of a vault.
