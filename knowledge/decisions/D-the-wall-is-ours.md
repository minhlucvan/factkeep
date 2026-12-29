---
id: D-the-wall-is-ours
type: decision
date: 2026-12-28
status: active
title: An agent that runs by itself stands behind a wall of ours, and people write to it on its page
---

# An agent that runs by itself stands behind a wall of ours, and people write to it on its page

## Decision

The owner accepted this on 28 December 2026, with the change `run-dsh-agents`. The trial of the same day met its bar. On 29 December 2026 the owner decided that the wall needs no Docker: "drop docker".

- **The wall, the keys and the limits stand outside the program that runs the agent.** We never count on a sandbox, a permission or a promise of that program.
- **The wall is the one that macOS has.** `sandbox-exec` puts it up with a profile of ours, around the harness and all that it starts. There is no second kind of wall. Until another one is built, such an agent runs only on a Mac.
- **Without a wall that holds, no agent starts.** That counts also if Apple takes `sandbox-exec` away.
- **Behind its wall an agent asks nobody.** Outside of it, it can only propose.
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

## What the wall of macOS does less well than a container

Containers were built first, and the owner found Docker and OrbStack too costly for the people we build for: a large program that must run all the time, and an image of 1.6 GB.

- The agent runs as the person. One hole in the core of macOS is enough to get out.
- Memory and the number of programs are looked at from outside, so an agent can be over a limit for a moment. Nothing holds the processors.
- The agent cannot open a port of its own, so it cannot try a web page that it built.
- Others on the computer can reach the port of the proxy, so it asks for a secret word. It stands behind a wall of its own, so a fault in it does not have the rights of the person.
- Apple calls `sandbox-exec` deprecated, and does not document how to ask which programs stand behind a wall.

## What would reverse it

- In the trial, fewer than 8 of 10 real tasks are done, or clearly fewer than with Claude Code. Then we do not build it, and people go on starting their own agents.
- The wall keeps agents from doing ordinary work in more than 1 of 10 tasks, also after the hosts that they need are allowed. Then look at a container or a small virtual machine again.
- Someone gets out, or a version of macOS comes without `sandbox-exec`. Then a virtual machine is the only way.
- People need such agents on Linux. Then look at `bubblewrap` first.
