---
id: D-the-name-is-knowstrata
type: decision
date: 2026-12-25
status: superseded
title: The name is Knowstrata
---

# The name is Knowstrata

Replaced for release 0.1 on 28 December 2026: [[D-first-release-is-factkeep]].

## Decision

The project, the command and the packages are called Knowstrata. The lead applies the name everywhere before release 0.1. Nothing is published under Factkeep.

One sentence for the front page: an open-source knowledge base that AI agents build and people control. Each fact keeps its source and its history, each document rests on exact versions of facts, and when a source changes, everything above it says so. Agents, people and programs can read all of it as plain files.

## Why

- The owner chose it on 25 December 2026 from seven names.
- Strata are layers of earth. Each rests on the one below, and old layers stay. That covers sources, facts, insights and documents, where the old name promised only facts.
- A product called FactKeep works in a field close to ours. See [[C-name-is-free]].
- After a release, the old name would stay in users' Git history and on crates.io.

## Limits

- Many companies own the word "Strata" alone. Nobody has checked the official trademark registers. Do that before a large launch.
- Never use the product name as a mark inside stored data. Our own values start with `_`, and our own keys are below `sys/`.
- We may not say that agents answer better or read less with it. The first evaluation found neither, and nobody has measured agents that read files made by us.

## What would reverse it

A trademark owner objects, or a lawyer advises against it, before many people use the name.
