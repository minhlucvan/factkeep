---
id: D-commits-add-versions
type: decision
date: 2026-12-25
status: active
title: A commit adds versions and never overwrites
---

# A commit adds versions and never overwrites

## Decision

A commit names the version its author saw for every key it writes. If any of them moved, nothing is written. If none did, each write becomes a new version, and the old ones stay readable.

An author may also name keys they only read. A derived fact then cannot be saved on top of a source that changed in between.

## Why

- Past views need the past. Git gives this to files, and every other store must offer the same.
- Many agents write at once. Checking each fact stops lost updates without locking whole pages.

## What would reverse it

Storage grows faster than it is worth. Then add a separate, stated way to thin old versions. Legal deletion will also need its own design before 1.0.
