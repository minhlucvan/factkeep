---
id: Q-agents-around-the-clock
type: question
date: 2026-12-25
status: answered
title: Should work on tasks come before schemas and plugins?
---

# Should work on tasks come before schemas and plugins?

The owner described this use on 25 December 2026: a team of agents has a task board. A trigger starts a task. An agent pulls the task with its facts and artifacts to its own folder, edits them or makes new ones, and pushes them back. Another agent picks up the next task. The artifacts grow, and thousands of agents work day and night.

## The loop

| Step | What happens | State |
| --- | --- | --- |
| Trigger | A program outside, or a source that moved, makes a task. One reason makes one task | planned, [[D-agents-share-the-ledger]] |
| Claim | One agent gets it, for a limited time. If the agent dies, another can claim it | planned; the check of versions it needs is built and tested for every store |
| Pull | The task, its facts and its artifacts become a folder of plain files. A small list says which version each file is | **new.** Plain files from facts are being built for 0.1 |
| Work | The agent uses its usual tools on files | nothing to build |
| Push | Only what changed goes back, in one commit with the end of the task: facts as proposals, artifacts as new versions | **new** |
| Hand over | A comment says what is left, and a new task rests on what was made | planned |

**Push is the heart of it.** Each file goes back against the version that was pulled. If someone else changed the same thing in between, that part is refused and shown beside the other version, and nothing is overwritten. If a source moved during the work, the result is stored and says at once that it is stale.

## An agent is an artifact too

The owner added on 25 December 2026: an agent can itself be a folder. A machine needs only a name or a key to start acting as it, with its skills and its identity, and one or a thousand can run at once.

It needs no new concept. A folder is a list of files with their hashes, as the artifacts of a task are, and it is pulled the same way. Four things must stay apart:

| Part | What it is | How many |
| --- | --- | --- |
| Definition | The folder: instructions, skills, which tools it may use, which facts it starts with. It has versions | one for each agent |
| Name | Points to the version that is approved now, such as `agents/researcher` | one |
| Key | A secret that proves a machine may act as this agent. It can end and be taken back. It is never in the folder | one for each machine |
| Instance | One running copy, with its own claims | one or a thousand |

- **A name is not a key.** Whoever knows a name can read what it does. Only a key gives its rights. Until there is a sign-in, everyone who can open the store can use every agent.
- **Every version says who made it.** Agent, model and session are stored already. The version of the definition is added, so that a fault can be traced to the instructions that caused it, and all work of that version can be found.
- **A changed definition waits for a person.** It changes a thousand agents at once, and it is the best place for an attack. An agent may propose a change to its own folder, and never approve it.
- **A running task keeps its version.** A new one starts with the next task. Going back is pointing the name at the old version.
- **What instances learn goes to shared facts,** not into their own copy, which is thrown away. A lesson that should change how the agent works is a proposed change to its folder.
- **We use the formats that exist,** such as `AGENTS.md` and `SKILL.md`, so that a pulled folder works in the agent programs people have. We do not start the model.

## What growth needs

- **Artifacts of any size.** A file is stored under its hash, and a version points to it. So the same file is stored once. Big files belong in a folder or in S3, and not in Git or SQLite.
- **Old work that stays out of the way.** Nothing is deleted, so a pull gives only what a task rests on, and a search shows the newest versions.
- **Brakes.** A task that failed three times waits for a person. A chain of tasks has a limit in length, because agents that make tasks for each other never stop by themselves. Who did what, and with which model, is already stored with each version.

## What thousands of agents need

One thousand agents that each push every ten minutes make fewer than two commits a second. That number is probably not the difficulty. These are:

- **Many computers.** A SQLite file and a Git folder live on one. So this needs a server with Postgres, and S3 for files.
- **Rights.** Without a sign-in any agent can write everything, and an agent can approve its own work.
- **A person cannot read it all.** Rules must decide what a person sees: what is disputed, what costs money, and samples of the rest.

None of this is measured.

## What we do not build

The program that starts agents, a scheduler, or a new issue tracker. The board is a view of the tasks. Teams with GitHub Issues or another tracker can keep it, and a task then names the issue.

## Recommendation

Yes. Keep 0.1 and 0.2 as they are, and then build this before schemas and plugins. Files alone do not solve claims, collisions and handing over, so here Factkeep has a real chance to be better. The smallest proof: ten agents on one computer, SQLite, 100 tasks in chains of three, some agents killed in the middle and some editing the same artifact. All ten are instances of two agents that are pulled by name, and one of these gets a new version in the middle. It holds if every piece of work names the version of the agent that made it, no task is lost or done twice, no change is overwritten, and it does better than the same agents with a shared Git folder and a task file.

Postgres, S3 and the sign-in follow only if that proof holds.
