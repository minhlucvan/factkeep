# Tasks for people and agents

## Why

A task was made for agents: a person could give one, but could not say until when, could not begin or tick one, could not change its words, and saw it nowhere near the page that it is about. The owner found that hard to use, and approved the design in which people and agents share one list of tasks on 29 December 2026.

## What Changes

- **A task is for a person or an agent,** and may have a last day.
- **A person moves their own tasks** between to do, in work and done, drops them, and takes each move back. An agent moves its own by working.
- **The words can be changed** while someone works. The agent goes on by the words that it claimed, hears of the change, and its result says which words it followed.
- **A task stands on a page.** That says where people find it. What its work may change stays its scope.
- **A task can be opened as a page,** with one title for both.
- **Tasks are read by page, with all below it, and by person,** and each line says in one word where the task stands and which pages came out of it.

## Capabilities

### New Capabilities

- `tasks-for-people`: what people do with tasks by hand, where a task stands, and how it is read

### Modified Capabilities

None. What `agent-tasks` promises stays: one instance holds a task, a claim ends by itself, work stays in its scope.

## Impact

- **Owner of the change:** `crates/team`. The shapes are in `crates/contract`, the addresses in `crates/server`
- **Nothing stored changes its form.** A task gets optional fields. One without them reads as before

## Not in this change

- Reminders, tasks that come again, and rights for whoever a task is for
- A board that a person orders by hand
