---
id: L-stop-only-your-own-programs
type: lesson
date: 2026-12-25
status: absorbed
title: Stop a program only by the process id you started
---

# Stop a program only by the process id you started

## What happened

A maker stopped its demo with a `pkill` whose options were in the wrong order. The options were read as patterns, so it also matched programs of the owner and of other sessions. Some browser helper programs restarted, and commands in other worktrees may have been cut off.

On the same day another maker copied files into a scratch folder that belonged to someone else.

## Step changed

[Team](../Team.md), under "Sharing one computer".
