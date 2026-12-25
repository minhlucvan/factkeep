# Proposal

## Why

`factkeep check` says "nothing needs attention" for a store without any fact. Someone who points it at the wrong folder, or at notes whose words it does not know, reads that as good news.

## What Changes

- A check says how many facts it looked at, and says plainly when there were none.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `review`: a check of no facts does not read as a clean one

## Impact

`factkeep-app`, the command line and the MCP server. The JSON of `check` gains the field `checked`. The exit code stays 0, because an empty store is not a mistake. Out of scope: finding out why a note is not a fact.
