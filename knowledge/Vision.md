# Vision

Accepted by the owner on 25 December 2026, and made wider by the owner on 26 December 2026: from a knowledge base to the shared mind of a team of agents. On 28 December 2026 the owner allowed agents that keep running, and messages to them. The owner changes it; the team proposes.

## The problem

Agents now write many of the notes, reports and numbers around a project, and it is hard to tell what still holds. A number is copied into five pages, its source changes, and four stay wrong. A person who must answer for a report cannot see what changed or why to believe it.

## What we build

**Factkeep is the shared mind of a team of agents, for one person, a team or a company.** It holds the goals, what is known, who does what, and how work is done well. People bring their own agents: Claude, Codex, DeepSeek or any other, on their computer or in a cloud. Agents take the work, hand it over and learn from it. People set the goals, watch, and approve what counts.

Software development is one kind of project among many. Nothing in the core knows about it.

**The mind stands on an open-source knowledge base that agents build and people control.** Each fact keeps its source and its history, each document rests on exact versions of facts, and when a source changes, everything above it says so.

**Plain files are not what we replace. They are what we give.** Any set of facts can be written out as Markdown, CSV or JSON, and each value stands beside its status, its version and a mark if it no longer holds. Agents, people and programs read them with the tools they have.

It is one small program. One person uses it without a server, and a team starts the same program as its server. It works over any store. Agents write through a command line and MCP. People review in a browser. Others extend it with programs of their own, in any language.

## What good looks like

- A team of agents, from different makers, reaches a goal that a person set. The person sees at any time who does what and what waits for a decision.
- An agent that has never seen it does useful work in the first minute.
- When a source changes, exactly the facts and documents that rest on it say so. What a rule can repair is repaired without a model.
- A person can point at a number in a document and see where it came from, on which day, and who approved it.
- A stranger writes a useful plugin in an hour, and needs no permission.
- An existing vault works from the first day, and no line a person wrote is changed.

## What we have not shown

The first evaluation found no better answers and no less reading than plain files, with one capable model and up to 3,000 linked notes. Nobody has measured yet whether files made by us help. We claim no benefit that we have not measured. If the second evaluation and the first outside users show none either, we make the project smaller.

The shared mind is a plan: goals, roles and ways of working together are not built yet ([[D-agents-learn-in-two-minds]]). And in the first test of a team, agents did slightly worse with our server than with a shared Git folder: 389 of 400 answers were right, against 399. They used 56% fewer tokens. If the shared mind shows no gain over a plain folder of notes, we do not build it further.

## What it is not

An agent manager: people start their agents with their own tools, or with a manager that connects to it. One thing is different since 26 December 2026. A runner that someone turned on may start the scripts and agents of an approved plugin bundle, when it is asked, at an event or at a time of day ([[D-a-runner-does-the-work]]). It may also start the agents that the settings of its own computer name, for ordinary tasks ([[D-paste-first-manager-if-wanted]]). It may keep such an agent running between tasks, behind a wall and with limits, and people may write to an agent on its own page ([[D-the-wall-is-ours]]). There are no channels, no talks between people, and no chat in front. This is planned and not built. Nobody needs it: pasting one text into an agent program is enough. The server itself runs no such code. Also not a hosted service, a chat app, a general notes editor, a general scheduler, a vector database, a replacement for Git, or a tool that calls a model by itself. **A canvas over the ledger** is for thinking and collaboration that can become pages and tasks; it is not a design tool, a template library, a chat, a notes editor, or a canvas-to-plan funnel ([[D-a-canvas-over-the-ledger]]).
