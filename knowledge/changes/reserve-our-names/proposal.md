# Proposal

## Why

Factkeep keeps things of its own beside people's facts: works, reviews, and soon tracked files. Until now each took an ordinary name, `work` or `reviews/`, that a person may already use for something else. After the first release such a name cannot be taken back cheaply. One rule for all of them, set now, leaves room for later versions and takes little from people.

## What Changes

- A value that is an object with one single name starting with `_` belongs to Factkeep. `work` becomes `_work` and `review` becomes `_review`.
- The key `sys` and every key below it belong to Factkeep. `reviews/<work>/...` becomes `sys/reviews/<work>/...`.
- Writing such a name that this version does not know is refused, in every store and also in a dry run.
- Moving a fact into or out of `sys` is refused.
- Reading never fails because of the rule.

Out of scope: who may write a known name, a warning about notes that already use one, and evidence that starts with `=`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`: refuses unknown names of Factkeep's own, and still reads them
- `changing-facts`: a dry run and a move refuse too
- `command-line`: every command that writes says what is reserved
- `mcp-server`: the same answer for an agent

## Impact

`crates/contract` owns the rule and the list of known names. `crates/app` gains one check for moves. No store changes, and no new import rule is needed.
