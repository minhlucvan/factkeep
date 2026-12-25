# Proposal

## Why

Two changes met. One hides everything below `sys/` from a search. The other promises that someone who already has a folder `sys` of their own sees its facts like all others. With both, their notes vanish from `check` without a word.

## What Changes

- Only the places where Factkeep itself writes are left out: `sys/reviews`, `sys/tasks` and `sys/locks`. Any other fact below `sys/` is shown.

## Capabilities

### Modified Capabilities

- `asking`: what is left out is named exactly.

## Impact

`crates/contract` says which places are ours, and `crates/app` asks it.
