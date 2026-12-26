# Close gaps in scopes

## Why

Building `give-tasks-a-scope` showed three ways to work without the rules of a scope. None is in its scenarios:

- **A refused page is still given.** If a person refuses the only version of a page, a claim brings it, marked as not approved. The agent reads what a person has just rejected.
- **A task without a scope from an agent that has one.** An instance that named itself must name its claim, and then the new task gets the scope. A program without a name of its own can leave the claim out. Its task gets no scope, and whoever claims that may write anywhere.
- **An agent hands work to itself.** It may ask for a task in another scope, because that is how work is handed over. But it can then claim that task beside its own, and so write in both.

## What Changes

- A version that a person refused is no page. If no other version is left, the scope has none.
- An agent without a chosen name that holds a task with a scope is refused if it asks for a task and names neither its claim nor a scope.
- While an agent holds a task with a scope, it cannot claim a task that came from it and lies outside. Its inbox does not offer it either. After the first task is over, it can.

## Capabilities

### Modified Capabilities

- `agent-tasks`: which version of a page applies, and two ways out of a scope

## Impact

`crates/core` owns which page applies, and `crates/team` the rest. No new shape, setting or dependency.
