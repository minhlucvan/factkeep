---
id: D-agent-teams-on-one-server
type: decision
date: 2026-12-26
status: active
title: Agent teams share one server, and an agent needs only a key
---

# Agent teams share one server, and an agent needs only a key

## Decision

The owner asked for this on 26 December 2026: an agent needs only a key, for MCP or the command line. Then it has its inbox, outbox, artifacts and workspace, and works with other agents in sequences and fan-outs, with locks and history. People follow it in a web app. It comes before the other steps of the [Roadmap](../Roadmap.md).

It builds on [[D-agents-share-the-ledger]] and answers [[Q-agents-around-the-clock]]. The sign-in that the first note waits for is part of it.

## The words

| Word | Meaning |
| --- | --- |
| Task | Something to do, that one agent claims. A fact below `sys/tasks/` |
| Artifact | What a task takes in or gives out: a document, table, page, file or folder. A fact with the value `_artifact`, under any key |
| Agent | An artifact below `agents/`, a folder with `AGENTS.md` and what else it needs. Its newest approved version is the one that works |
| Instance | One running copy of an agent. One or a thousand work at once, with one key or many |
| Inbox | The tasks that an agent can claim now, and those that it holds |
| Outbox | The tasks that an agent asked for, and what it made that waits for approval |
| Workspace | One store with its files and its keys. On an agent's computer, the folder that holds a pulled task |

## A task

- **What it says:** a title, a goal, which agent it is for (or any), its inputs, the tasks that come before it, and what it locks.
- **State:** `open`, `claimed`, `waiting` for a person, `done` or `dropped`.
- **Sequence:** `after` names tasks. A task is ready when all of them are done, and their outputs are then inputs of it too.
- **Fan-out:** a task asks for many tasks in one commit, and one more that comes after all of them. All or none are made.
- **Inputs are exact.** The claim fixes the version of each input. The outputs are written down with their versions. So each result can be followed back through every task, agent and version.
- **A claim** goes to one instance and ends at its time. Push, renew and drop name the claim, which is the task's version at that moment. A late instance whose claim was given to another is refused, and nothing of it is written.
- **A lock** is a fact below `sys/locks/`, written in the commit of the claim. Two tasks that lock the same key are never claimed at once. It ends with the claim. Without a lock, two tasks may change one artifact, and the second push is a conflict.
- **Brakes:** after three claims that ended without a result, the task waits for a person. A task made by a task is one deeper, and the depth stops at 10. One task asks for at most 200 others.
- **If a task before it is dropped,** the next one waits for a person.
- **The same reason makes one task.** Whoever asks can give a `reason`, and the key comes from it.

## Pull and push

- **Pull** gives a folder of plain files: `TASK.md`, `inputs/`, `outputs/`, the agent's own folder, and one small list with the version and hash of every file.
- **Push** sends only what changed, as one commit: artifacts, facts, the end of the task, and new tasks. All of it or nothing.
- **A conflict writes nothing.** It names each artifact that moved, and the other version is put beside the agent's own. Nothing is merged silently.
- **An output rests on the inputs of its task,** at the versions that were claimed. So an output whose source moved is stale at once, by the rule we have.
- **Files are kept once, by their SHA-256,** in a folder beside the store. Bytes are sent first, and a commit that names bytes we do not have is refused.

## Keys and rights

- **A key belongs to one workspace, one name and one role.** The request never says which workspace. So no request can reach another one ([[D-accounts-stay-separate]]).
- **Roles:** `read`, `work`, `approve`, `manage`. Each may do what the one before may. A key for an agent has at most `work`.
- **The server says who wrote.** Agent and person come from the key. Model and session are what the writer says.
- **An agent never accepts.** Its facts and artifacts are `proposed`. Since 28 December 2026 the ledger can accept them by a rule that a person approved: [[D-approve-ahead-of-time]]. If it changes an accepted fact, the new version is proposed. It cannot write below `sys/` except through tasks, and cannot approve a new version of an agent.
- **A key is 256 random bits,** shown once. Only its SHA-256 is kept, in a file apart from the facts. It can have an end, and can be taken back at once.
- **The server listens on this computer only,** unless told otherwise. For other computers it stands behind a proxy that does TLS, and it says so.

## Parts

| Part | Where |
| --- | --- |
| Shapes of a task and a lock | `crates/contract` |
| When a task is ready, may be claimed, must wait | `crates/core` |
| Tasks, artifacts, pull and push, over any store | `crates/team` |
| Workspaces, keys, HTTP, MCP over HTTP, the web app | `crates/server` |
| A store over HTTP, equal to the others | `crates/store-remote` |
| The page | `crates/review` |

The crates `team` and `server` are apart because the command line works with teams over a local store without any server. A computer with only the command line uses `store-remote`.

## What is not in it

- Starting agents and running models. A small example shows a loop, and any agent program can do it.
- OAuth. A connector on claude.ai needs it. Programs that can send a header with a key, such as Claude Code, do not.
- Postgres and S3. One server with SQLite and a folder must first show its limit, and we write the measured number down.

## Proof

Ten agents on one computer, 100 tasks in chains and fan-outs, some killed in the middle, some editing the same artifact, and one agent that gets a new version on the way.

1. No task is lost or done twice, and no change is overwritten.
2. Every output leads back to its task, its inputs and the version of the agent that made it.
3. A key of one workspace reads and writes nothing of another.
4. An agent cannot approve, by any way in.
5. With 100,000 finished tasks, a claim takes less than 100 ms.
6. It does better than the same agents with a shared Git folder and a task file, or we say that it does not.

## What would reverse it

The comparison in point 6 shows no gain, or teams already have a task board and want only the artifacts. Then the tasks go, and pull and push stay.
