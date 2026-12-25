# Proposal

## Why

A fact with no source is a rumour. An agent also needs the words around a number, and a date to look again. The command line, the vault and the MCP server all need these, so they enter the contract once, before those parts are built.

## What Changes

- A fact can carry evidence, free text and a date by which someone must look again.
- One rule lists every fact that needs attention, and why.

## Capabilities

### New Capabilities

- `review`: which facts need attention, and the reasons

### Modified Capabilities

- `store`: everything an author wrote comes back unchanged

## Impact

`factkeep-contract` gains the fields, `factkeep-core` the rule. Out of scope: comparing a quote with its source, and showing reviews to people.
