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

`cargo xtask archive` runs every check before it archives, and refuses if one fails. The first fix was a sentence in the skill. It did not hold: the next change was archived too early as well, with a test that named the wrong scenario.
