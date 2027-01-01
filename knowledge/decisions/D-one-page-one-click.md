---
id: D-one-page-one-click
type: decision
date: 2027-01-02
status: proposed
title: One page for every agent, and one click to set it up
---

# One page for every agent, and one click to set it up

## Decision

Owner comments C4 and C6 on the 0.5 onboarding walk: the new-agent UI must be the same as admin's, and setting up an agent must be one click — no Mac chooser, no terminal, no code, no steps; Claude opens Claude Code or Cowork with the prompt; built-in asks only for a DeepSeek key that is not saved.

- **One page for every agent, admin included.** Face, name, one state line, **With** (Built-in, Claude Code, Claude Cowork, Codex, Another), **Model** (no Profile), one primary action, the same tabs, the handbook on the page. Admin's job words and its round live in the same frame; the separate Set up admin UI goes.
- **The click is the yes.** The handbook stands on the page and the primary button (“Start researcher”, “Start admin”) is the person's yes to the handbook and the program. A changed handbook asks again; a person who may only read sees no button; nothing starts before the yes.
- **Built-in, one click.** With a DeepSeek key in Vault one press starts it; with none, one small dialog asks for it once (with a link to where to get it), keeps it sealed in Vault and never shows it again. Factkeep prepares the runner without questions — the click covers privacy and the download — and starts it with a daily default of 5 million tokens. A browser away from the desktop app, or a Mac that cannot run it, says so plainly and offers Claude.
- **The desktop carries out fixed requests; a page calls no shell.** The page only asks its server to start a built-in agent or to open a program with a prompt. The desktop app, signed in to its own server, watches for those fixed requests and acts with the bundled `factkeep` and a fixed set of programs. A page still cannot run an arbitrary command.
- **Claude, one click.** The server builds a prompt that names the space, the agent, how to join with the existing `factkeep login … --as agents/<name>` and the waiting work, with no Factkeep key, provider key or person's name. The desktop opens Claude Code with it (Cowork gets it on the clipboard and comes forward); the browser shows the prompt with **Copy prompt**. Claude works while its window is open and what it reads goes to Claude's maker.
- **Create a space in one form.** One dialog over Home: a name, a prompt prefilled with the default, folders and files, then how it is made: a plain space, or With AI (Built-in starts on the task; Claude gets the prompt and the task waits in To do). The space is made first; the task Set up this space is created with the prompt and files, handed and plan-first; built-in uses admin, Claude uses a small fixed Claude window agent.
- **No named profiles.** Access belongs to the agent (see [D-access-belongs-to-the-agent](D-access-belongs-to-the-agent.md)).

## Why

- Two agent UIs and a three-step terminal setup made the second day as heavy as the first. One page and one click keep the promise of “open and write” while still asking a person before an agent reads their pages.
- The runner and the model key stay where they are useful — on the Mac, outside the agent — without becoming the face of the product.
- Fixed server requests let the app act without giving pages a shell, so the safety promise stays.

## What would reverse it

- A hosted runner makes the local runner preparation unnecessary; the click would then ask the server to start a hosted instance instead.
- If the only reliable way for an agent to join is a one-use link with no computer login, the Claude prompt would carry that link instead of `factkeep login`.
- A daily limit editable in Settings needs a runner-owned setting on the Mac, not a server field; if the owner wants it on the page, that is its own change.
