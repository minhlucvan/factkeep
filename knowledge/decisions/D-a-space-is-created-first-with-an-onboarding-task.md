---
id: D-a-space-is-created-first-with-an-onboarding-task
type: decision
date: 2027-01-01
status: proposed
title: A space is made first, and its onboarding task is handed to the assistant
---

# A space is made first, and its onboarding task is handed to the assistant

## Decision

**Create a space** with **Start with AI** makes the new space first, keeps the files in a hidden folder of it, and puts a real task page in it: **Set up this space**, plan first, not yet handed over, for the space's built-in assistant **admin**, with the person's words and files. The new space opens on that task page. The person reads or edits it and presses **Hand over**, the ordinary task button. Because the task starts plan first, admin writes a plan; the person reads it on the plan page, says what should be different there if needed, and presses **Approve and start**. The plan's steps then become ordinary tasks, and admin builds the space in its own space: pages and files, a home page, an overview, and a page about what the space is for.

The app does not run a custom build page, does not approve a plan, and does not execute one. It only makes the space, stages the files and writes the onboarding task. Without AI, Create a space still copies the files in. The assistant is admin because a brand-new space has only its built-in admin; offering other agents that are not there would be a false choice.

## Why

- The owner said the flow was right but the UX was not: the plan and its approval belong in the task flow everyone already knows, not in a separate build page with a custom plan format. A real task in the real space is 90% of the normal flow; the 10% onboarding is making the space first, putting the files in and writing the task page.
- The space must exist before a task about it can be handed to its assistant. Making it last forced the custom page and an app that executed a plan. Making it first lets the task, its inputs and its admin live together.
- Plan first is kept by the ordinary hand-over when the task was made plan first (`give_task` keeps `plan.first`). No new contract or task machinery is needed.
- The files are inputs of the task, so the assistant works from them in both the plan and the build; they stay in the new space, hidden from lists.

## What would reverse it

- People want to pick another assistant for a new space. Then create the new space with that agent (or copy it in) before the task, and offer the choice again; until then the built-in admin is the only real one.
- Assistants cannot follow the onboarding wording well enough to plan and build. Then add a skill for the task to admin's handbook and keep the same task, plan and hand-over; do not bring back a custom build page.
- The app needs a deterministic result when no assistant is connected. Then offer a plain copy (which Create a space already has) and keep AI as the opt-in task flow.

## Amended, 2 January 2027 (owner comment C3)

Creating a space is one dialog over Home: a name, a prompt prefilled with the default, folders and files, then how it is made — a plain space, or With AI (Built-in starts on the task at once; Claude gets a prompt and its task waits in To do). The space is still made before the task; the task **Set up this space** holds the prompt and files, is handed and plan-first. The old Start with AI checkbox, the separate page and the “Assistant: admin” line are gone; old `/create-space` links lead to the dialog. See `create-a-space-in-one-form` and `D-one-page-one-click`.
