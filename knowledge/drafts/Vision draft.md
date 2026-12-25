# Vision draft

Proposed on 25 December 2026, to replace [Vision](../Vision.md). The owner changes it; the team proposes.

## The problem

Agents now write many of the notes, reports and numbers around a project, and it is hard to tell what still holds. A number is copied into five pages, its source changes, and four stay wrong. A person who must answer for a report cannot see what changed or why to believe it.

## What we build

Knowstrata is an open-source knowledge base that AI agents build and people control. Each fact keeps its source and its history, each document rests on exact versions of facts, and when a source changes, everything above it says so.

**Plain files are not what we replace. They are what we give.** Any set of facts can be written out as Markdown, CSV or JSON, and each value stands beside its status, its version and a mark if it no longer holds. Agents, people and programs read them with the tools they have.

It is a small program and not a server. It works over any store. Agents write through a command line and MCP. People review in a browser. Others extend it with programs of their own, in any language.

## What good looks like

- An agent that has never seen it does useful work in the first minute.
- When a source changes, exactly the facts and documents that rest on it say so. What a rule can repair is repaired without a model.
- A person can point at a number in a document and see where it came from, on which day, and who approved it.
- A stranger writes a useful plugin in an hour, and needs no permission.
- An existing vault works from the first day, and no line a person wrote is changed.

## What we have not shown

The first evaluation found no better answers and no less reading than plain files, with one capable model and up to 3,000 linked notes. Nobody has measured yet whether files made by us help. We claim no benefit that we have not measured. If the second evaluation and the first outside users show none either, we make the project smaller.

## What it is not

A hosted service, a chat app, a notes editor, a scheduler, a vector database, a replacement for Git, or a tool that calls a model by itself.
