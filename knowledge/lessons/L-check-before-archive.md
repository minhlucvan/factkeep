---
id: L-check-before-archive
type: lesson
date: 2026-12-25
status: absorbed
title: A change was archived before its record was finished
---

# A change was archived before its record was finished

## What happened

A script that edited the plan stopped half way, and the next command archived the change anyway. OpenSpec does not read `verification.md`. The `evidence` check caught it afterwards, before anything was committed.

## Step changed

Step 8 of `.agents/skills/factkeep-change/SKILL.md` now runs only when step 7 passed and `verification.md` is complete.
