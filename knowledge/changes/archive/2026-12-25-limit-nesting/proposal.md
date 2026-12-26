# Proposal

## Why

Building the SQLite store showed two ways to lose a fact in any store that keeps JSON:

- A value with about 127 lists inside each other can be written and never read again. Every reader of that key then fails for ever.
- The usual JSON reader gets the last digit of some fractions wrong.

SQLite guards against both by itself. The memory store accepts the deep value, so two stores answer the same commit differently, and a new store would have to find both traps again.

## What Changes

- Every store refuses a value with more than 64 levels, with its own error that names the key.
- Every store returns numbers exactly, and the shared suite proves it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`: gains the limit and the promise about numbers.

## Impact

`crates/contract` gains one constant, one error and one method. Every store calls the method. `serde_json` reads fractions exactly in the whole workspace.
