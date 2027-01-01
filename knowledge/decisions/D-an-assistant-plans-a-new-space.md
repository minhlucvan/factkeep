---
id: D-an-assistant-plans-a-new-space
type: decision
date: 2027-01-01
status: proposed
title: An assistant may plan a new space, and the person's browser creates it after the yes
---

# An assistant may plan a new space, and the person's browser creates it after the yes

## Decision

**Create a space** makes a new space from a name and any folders or files. Without AI, Factkeep copies them in and there is nothing else to decide. With **Start with AI**, the person chooses an assistant of the space (admin by default), says what the space is for, and begins a real task whose inputs are the files. The assistant investigates and writes a plan page. The person reads the plan and either asks for changes or approves it. Only after the approval does a new space exist: Factkeep makes it with the person's own browser session, writes the pages and files the plan names, and leaves out what it left out. The assistant does the investigation and the design; the app applies the approved plan; no assistant ever receives a key, and no key is shown.

AI is not the default, and no account, model or key is needed to make a space. The task, the assistant, the task inputs and the plan are the existing agent stack: admin, DeepAgent or a window agent such as Claude Code can take the task. Nothing new is started on the computer and no hosted model is added.

## Why

- The owner rejected “clean space”: a space can be for anything, and AI is a choice, not the only way in.
- People have folders and files of every kind. Filtering to Markdown, or asking which kinds, would be a wall; every file becomes a page or a file page.
- A plan the person approves before anything exists is the smallest honest gate. The assistant proposes; the person decides; the person's own rights make the space.
- The new space's one-time key is the reason the app makes the space: only the person's browser can receive it and stay signed in without showing it. An agent that made a space would have to be given a key for it and would have to deliver that key to the person.
- A hidden build area keeps *My space* calm. The task and its plan are real pages and a real task; after the approval the plan and brief are moved to the trash, and the hidden folder of files stays hidden and listed nowhere.

## What would reverse it

- A cloud account and a hosted assistant make it natural for an assistant to create a space directly. Then the assistant may receive a space through the server with the person's consent, and the app can show the space it made; the plan and approval stay.
- Assistants prove they cannot follow a plan format. Then give the built-in admin a skill for this task and let plan-first jobs carry it instead of a plan page the app reads.
- People want the approval inside the task's ordinary result review rather than on the build page. Then move the plan to the task's result and keep the same approval gate.
