# Proposal

## Why

Agents that work together need to know what to do next, who does it, and what came of it. Today each project invents this with chat messages and files, and loses it when an agent stops. The owner asked for it on 26 December 2026: see [[D-agent-teams-on-one-server]].

## What Changes

- Anyone with the right role can ask for tasks, in a sequence or as a fan-out, all in one commit.
- One instance claims a task for a time. If it stops, the claim ends and another one gets the task.
- A push writes artifacts, facts, the end of the task and new tasks in one commit, or nothing.
- What an agent writes is always a proposal.
- A person answers for a task that waits. Brakes stop tasks that fail again and again, or that make ever more tasks.
- Everyone can see the inbox, the outbox, the whole chain of a task, a board, and what changed since a commit.
- `find`, `check`, `due`, and `get` without a key leave out what is below `sys/`, unless the scope names it.

## Capabilities

### New Capabilities

- `agent-tasks`: asking for, claiming, finishing and following tasks

### Modified Capabilities

- `store`: says what changed after a commit
- `asking`: leaves out what Factkeep keeps for itself

## Impact

`crates/contract` holds the shapes, and gets a call with a ready body. `crates/core` gets the rules. `crates/team` does the work over any store. `crates/app` can prepare a change without writing it, so that a push can hold facts.

Out of scope: keys, HTTP, the page, pull and the files of artifacts, starting agents, and approving an artifact. Other changes add those.
