# Design

## Context

The owner's lead session decided the first two rules. This replaces "Only a decision counts as an approval" in the change `harden-tasks`.

## Goals / Non-Goals

**Goals:** nobody sees two answers about the same version. **Non-Goals:** priorities between requests.

## Decisions

- **Whoever uses the rule says which writer can be believed.** On a server the key proves who wrote, so a version counts if it is `supported`, and its author is a person and no agent. In the local review app anyone can write any name, so there only a sealed decision counts.
- **A person who refuses what a person wrote takes an approval back.** An agent without any other approved version then gets no task.
- **Order is a number in the task,** and not a small difference in time, because a time that is not true would be shown to people. The board shows the newest request first, and inside it the first task first.
- **A note is enough to end a task without a result.** Some work ends with "there was nothing to do", and the next one must be able to read that.

## Risks / Trade-offs

- [A person changes an agent and does not know that this approves it] → the page of the web app and the notes in `docs/limits.md` say so.
