---
id: D-agents-share-the-ledger
type: decision
date: 2026-12-25
status: active
title: Agents work together through facts, not through a chat
---

# Agents work together through facts, not through a chat

## Decision

The owner accepted this on 25 December 2026.

Only one new thing is stored: a task. The rest exists or is a way to ask.

| Agents want to | How | State |
| --- | --- | --- |
| Propose | Write a fact with the status `proposed` | built |
| Approve or refuse | A person decides about one version in the review app | being built |
| Message | A comment on a fact, an artifact or a task. There is no message without a subject | being built |
| Share | Work in one store. Everyone who can open it reads all of it | built |
| Watch | Ask what changed in a scope since a commit. The agent keeps the number of the last commit it saw | planned |
| Hand over | A task, with a comment that says what is left | planned |

## A task

A fact below `sys/tasks/`, with the value `_task`: what to do, its state, who has it, and until when. It rests on the facts it is about.

`open` → `claimed` → `done` or `dropped`. A claimed task can be `waiting` for an answer.

- **One agent gets it.** To claim is to write a new version that names the version seen. Of two agents, one wins and the other gets a conflict. The shared suite already proves this for every store.
- **A claim ends by itself** at its time. A dead agent cannot hold a task.
- **One reason makes one task.** Its key comes from the reason, such as the fact and the version that moved. The second attempt is a conflict.
- **We start nothing.** No task calls an agent, so tasks cannot run on by themselves. An agent or a program outside asks for open tasks. Since 26 December 2026 this holds for the server, and a runner may start the tools of a bundle: [[D-a-runner-does-the-work]].
- **A person must still approve.** Finishing a task approves nothing. Since 28 December 2026 a person can accept a kind of change ahead of time, which is no approval: [[D-approve-ahead-of-time]].

## What must wait for a sign-in

A share between spaces, a private space, and "an agent cannot approve its own work" are rules only if we know who asks. Until then a space is a scope that keeps things tidy, and the documents say so.

## Looked at instead

[A2A](https://aaif.io/blog/a2a-v1-0-a-builder-s-guide-part-1-discovery-tasks-and-clients) and the [tasks of MCP](https://modelcontextprotocol.io/extensions/tasks/overview) send a task to one agent and follow it while it runs. In the pages we read, neither lets one of many agents claim a task that lies open. They carry the talk, and we keep what must last. Our states can be mapped to theirs.

## Smallest proof

Journey 4 with two agents and SQLite: one task from two triggers, one claim, one finished artifact, and one agent killed in the middle whose task is claimed again.

## What would reverse it

Agents need answers from each other within seconds. That is a job for A2A, not for a ledger.
