---
id: D-wiki-command-line-first
type: decision
date: 2026-12-25
status: active
title: The wiki command line comes first
---

# The wiki command line comes first

## Decision

Release 0.1 is a command line that looks after an existing Markdown vault. Databases, SDKs and the review app follow.

## Why

- The owner has a large vault and wants to run it this way.
- Files in Git already have history, so past views can be tried on real data early.
- `check` helps a vault that never adopts the rest.

## What would reverse it

An app team with a database is ready to use it before the command line is.
