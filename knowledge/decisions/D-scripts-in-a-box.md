---
id: D-scripts-in-a-box
type: decision
date: 2026-12-27
status: proposed
title: Small scripts run in a box that reaches nothing, and only after cheaper steps
---

# Small scripts run in a box that reaches nothing, and only after cheaper steps

## Decision

Proposed on 27 December 2026 with the change `run-scripts-in-a-box`. **The owner allowed scripts in such a box on the server the same day.** The owner chose JavaScript on 28 December 2026. What runs the WebAssembly waits for the trial, and nothing is built.

- **One language, JavaScript, run by QuickJS inside WebAssembly.** Wasmi runs the WebAssembly, unless a trial shows that it is too slow.
- **A script gets values and gives values.** It has no files, network, clock, chance, store or key, and the same input gives the same answer.
- **Its helpers are inside the box too,** as one library that we look after. Those that repeat a rule of Factkeep are the same code, from `crates/core`.
- **It may run on the server,** in a process that opened no store. This makes "the server never runs code" of [[D-a-runner-does-the-work]] narrower: no code that can reach anything.
- **The cheapest step that can do the work does it:** a kept answer, a condition, a formula or built-in sum, a script in the box, a script of a runner, an agent.
- **Asking with a script needs no yes. Deciding with one does.**
- **Agents write the scripts and look after them,** in the bundles of a space, with their tests in the same version. Git is a copy. The owner accepted this on 28 December 2026.
- **A script that cleans or extracts may update without a person,** if a person allowed it for that script, its tests pass and few answers change. The owner accepted this the same day. It is the one exception to "code always needs a person" in [[D-approve-ahead-of-time]], and a mandate still never covers code.

## Why

- Mandates, queries, sources, tools and playbooks each need a few lines of code. One box is one thing to protect, to learn and to test.
- [RUSTSEC-2026-0709](https://rustsec.org/advisories/RUSTSEC-2026-0709.html) shows what happens without a second wall: short, plain JavaScript could break out of the engine into the program around it.
- [[D-plugin-standard]] put WebAssembly aside because most people cannot write a module in an hour. Here they write JavaScript, and WebAssembly is only the wall.
- The same input gives the same answer, so an answer can be kept, repeated and checked. An agent or a script of a runner cannot promise that.

## What would reverse it

- More than 1 in 20 updates that came without a person are taken back. Then each one needs a yes again.
- Fewer than three of ten real jobs need a script once the built-in rules exist. Then nothing is built.
- A flaw passes both WebAssembly and the process. Then the box moves to the runner.
- In the trial the box is too slow for 10,000 short texts with either way of running it.
