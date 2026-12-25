---
id: D-openspec-inside-the-vault
type: decision
date: 2026-12-25
status: active
title: OpenSpec runs inside the vault
---

# OpenSpec runs inside the vault

## Decision

Behaviour changes follow OpenSpec 2.4.2, with our own schema in `schemas/factkeep`. Its root is `knowledge/`, reached through a link named `openspec`, so specs, decisions and lessons share one vault. The schema adds one file to the standard steps, `verification.md`, with the red and green test runs.

## Why

- Specs here describe the whole system and change with each piece of work, which suits code that will live for years.
- It is plain Markdown and asks for few steps. Spec Kit and BMAD ask for more, and Kiro needs its own editor.
- The owner already uses it and already keeps a typed vault. One place avoids a second home for the same fact.

## What would reverse it

- A future OpenSpec no longer works through the link, or changes files it does not own.
- Windows contributors join in numbers: Git links need a setting there.
- Specs drift from the code even with the `scenarios` check.
