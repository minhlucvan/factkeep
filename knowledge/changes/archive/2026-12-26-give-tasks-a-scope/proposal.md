# Each task has a scope

## Why

An agent must know where its work belongs, and act only there. Today a task names its inputs, but nothing says which rules apply to it, and an agent that holds it can propose a change to any key. With many kinds of work, an agent then misses what applies to it, or changes what belongs to others.

This is the first part of step 1 in [[D-agents-learn-in-two-minds]]. The owner said on 26 December 2026 to start.

## What Changes

- A task can name a scope: a key and everything below it. A task made from its work gets the same scope, unless it names another.
- A scope can have a page that says how work is done there: the artifact `<scope>/how-we-work`. The page `how-we-work` is for the whole workspace. It is approved, compared and kept like any artifact.
- A claim brings the pages from the workspace down to the scope, and the task keeps which versions they were.
- While an instance holds a task with a scope, it writes only in that scope. The refusal names the scope, and says how to ask for a task in another one.
- The board can be narrowed to a scope.

A task without a scope works as before.

## Impact

- Specs: agent-tasks, agent-workspace
- Crates: contract, core, team, then cli, mcp and server for the way in and out

## Not in this change

- Playbooks and questions. They are the next change, `learn-playbooks`.
- A key that is made for one scope. This change keeps honest agents in order. It is no wall, and the documents say so.
- The web app, beyond what the board already shows.
