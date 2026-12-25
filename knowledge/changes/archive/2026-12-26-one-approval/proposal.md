# Proposal

## Why

Two rules came out of using the web app. One page said that an agent is approved, and another said that it waits, because a person had written it and not decided about it. And twelve tasks for twelve months were claimed by name: April before January.

## What Changes

- What a person who may approve writes as `supported` is approved, as well as a version with a decision for it. One rule answers this for claims, agents, artifacts, the inbox and the outbox.
- A decision about a version counts more than how it was written, and decisions about other versions do not change it.
- Tasks of one request are claimed and listed in the order they were asked for.
- A task cannot end with nothing: no result, no new task and no note.

## Capabilities

### Modified Capabilities

- `agent-tasks`: all of the above
- `artifact-reviews`: a decision about another version leaves a decision alone

## Impact

`crates/core`, `crates/contract` for the number of a task, `crates/team`, and one call in `crates/review`. A task stored before has the number 0, so nothing has to be changed.
