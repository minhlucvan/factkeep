# Agents learn with playbooks

## Why

An agent that finds out how something is done forgets it with the end of its task. A note would not help: what waits to be read changes nothing. So what it learned must come with the next task that it fits, be named in the result, and be graded by what a person decided about that result.

This is the second part of step 1 in [[D-agents-learn-in-two-minds]]. It builds on `give-tasks-a-scope`.

## What Changes

- A playbook says when it applies, what to do, why it works, when not to use it, and what would end it. It lies in the scope it is for.
- An agent writes one at a push. Until a person approves it, only that agent gets it, with all its instances.
- A claim brings at most five playbooks that fit the task, each with its record.
- A push says which ones were used. A task can demand that.
- The record is counted from tasks and decisions. Nobody writes it.
- A playbook that a person refused, or that did not help five times in a row, is no longer given. It is never deleted.

## Impact

- Specs: playbooks (new)
- Crates: contract, core, team, then cli, mcp, server, and the pages in review

## Not in this change

- Sharing what no person approved with other agents. That is step 2, and the measurement of step 1 must come first.
- Questions with an end line, and tasks for what is due. They are the next change.
- Search by meaning.
