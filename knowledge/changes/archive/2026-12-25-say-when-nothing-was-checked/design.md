# Design

## Context

The app returns only what needs attention, so nobody after it can tell a sound store from an empty one.

## Goals / Non-Goals

**Goals:** an empty check never looks clean, for a person, a script or an agent. **Non-Goals:** guessing which folder was meant.

## Decisions

- **Count the facts in the scope and in the view,** also retired ones and those that cannot be read. The count is of what this view shows, so it tells nothing about later facts.
- **The words change only when the count is 0.** Rejected: the count in every answer, which adds words that few people need. The JSON always has it.
- **The exit code stays 0.** A new store has no facts, and a script that checks it should not fail. Reverse it if people rely on the exit code and miss an empty store.

## Risks / Trade-offs

- [A vault with one fact and many notes that are not recognised still looks clean] → the guide on existing notes says to look at the list of facts.
