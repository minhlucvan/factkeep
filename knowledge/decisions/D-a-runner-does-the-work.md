---
id: D-a-runner-does-the-work
type: decision
date: 2026-12-26
status: active
title: A runner starts the tools of a bundle, and the server never runs code
---

# A runner starts the tools of a bundle, and the server never runs code

## Decision

The owner asked for plugin bundles on 26 December 2026, with tools that are asked and events that ask them. The owner accepted the plan `run-plugin-bundles` and this change of the [Vision](../Vision.md) the same day.

- **`factkeep runner` may start scripts and agent programs, and act at a time of day.** It does this only for the tools of a bundle, on a computer where someone turned it on.
- **The server and the ledger start nothing.** A question is a task, and it waits until a runner or an agent takes it. On 27 December 2026 the owner allowed one exception, which is not built: small scripts in a box that reaches no file, network, key or store ([[D-scripts-in-a-box]]).
- **Code runs only with two words.** A person approves a version of a bundle in the workspace, and the settings of the runner's own computer name that exact version.
- **What a tool gives is a proposal,** as with every plugin: [[D-plugins-are-programs]].
- **A trigger is no pipeline language.** It asks one tool about one event. What must be done again still comes from the links: [[D-links-are-the-pipeline]].

This changes one rule of [[D-agents-share-the-ledger]], "We start nothing". It still holds for the server. It no longer holds for a runner. The depth of tasks, a limit for each day and a stop after five failures in a row take the place of the protection that the old rule gave.

## Why

- Without a runner, someone must notice each change, make the task and start an agent. The owner wants tools that answer when they are asked.
- A server that runs scripts would let a fault in one of them read every workspace on it. That breaks [[D-accounts-stay-separate]].
- Whoever may approve in a workspace should not be able to run code on the computer of someone else.

## Not shown yet

That agents with a bundle answer better than agents that write their own script. The change ends with that trial.

## What would reverse it

- The trial shows no gain for agent tools. Then they go, and scripts and triggers stay if people use them.
- People run the same tools with CI and a timer anyway. Then the triggers go.
