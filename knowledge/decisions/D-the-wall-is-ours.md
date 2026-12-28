---
id: D-the-wall-is-ours
type: decision
date: 2026-12-28
status: active
title: An agent that runs by itself stands behind a wall of ours, and people write to it on its page
---

# An agent that runs by itself stands behind a wall of ours, and people write to it on its page

## Decision

The owner accepted this on 28 December 2026, with the change `run-dsh-agents`. Nothing is built yet, and the trial in its part 1 can end it.

- **The wall, the keys and the limits stand outside the program that runs the agent.** We never count on a sandbox, a permission or a promise of that program.
- **Inside its container an agent asks nobody.** Outside of it, it can only propose.
- **We speak a common protocol with it,** the Agent Client Protocol, and open no port of the program.
- **The computer decides what may run and how much it may use.** No page and no server can widen that. Within it, a message from a person may wake an agent. This changed one sentence of [[D-paste-first-manager-if-wanted]].
- **People write to an agent on its own page.** There are no channels, no talks between people, and no chat in front.
- **Messages are kept, the work in between is not.** It is shown live, and its log stays on the computer of the runner, where it can be deleted.

## Why

- The owner asked for agents that work by themselves, can be written to, and are safe.
- An agent with a shell can change everything that runs with its own rights, also a rule or a plugin inside its harness.
- In CVE-2026-82533 an agent switched off the sandbox of its own harness over the local network.
- A stored version is never deleted. What an agent reads and prints can hold a password.
- A program that changes every week can be replaced if only a common protocol joins us to it.

## What would reverse it

- In the trial, fewer than 8 of 10 real tasks are done, or clearly fewer than with Claude Code. Then we do not build it, and people go on starting their own agents.
- The container keeps agents from doing ordinary work in more than 1 of 10 tasks, also after the hosts that they need are allowed. Then look at a virtual machine.
- Someone gets out of the container. Then a virtual machine is the only way.
