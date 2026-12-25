# Proposal

## Why

One note with a wrong date stops `find`, `explain` and `due` for everyone who shares the vault. A typing mistake by one person must not take the whole library away from a team.

## What Changes

- An answer uses every fact that can be read, and names each one that cannot, with the reason.
- `check` reviews the facts that can be read, where it used to review none.
- A move still needs every fact, and now promises so.
- What was public by a date is still refused while a fact cannot be read, but the refusal no longer names it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asking`: one bad fact does not stop the rest
- `changing-facts`: a move is refused while a fact cannot be read
- `command-line`: what `check` says about a note that cannot be read

## Impact

`contract` gains one error, `store-vault` returns it, and `factkeep-app` answers around it. The shapes of `find` and `explain` gain one field, left out when it is empty. Out of scope: repairing notes.
