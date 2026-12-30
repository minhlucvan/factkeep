---
id: D-office-files-stay-whole
type: decision
date: 2026-12-27
status: active
title: The real Office file is the truth, and our own small reader changes it
---

# The real Office file is the truth, and our own small reader changes it

## Decision

An Excel, Word or PowerPoint file stays the file that a person made. An agent changes it by small named edits, and every part that an edit does not need is copied as it lies. It is never turned into a form of our own. The owner decided this on 27 December 2026.

`crates/office` reads the package and its XML itself, and uses no general library for either. It refuses what it does not understand. Packing with DEFLATE is not written by us: `miniz_oxide` does it, with `adler2`. The owner said yes to these two, and to nothing larger, on the same day.

`crates/office` takes the address of a cell and what it is set to from `crates/contract`, so that every door names a cell in the same words. Its tests use the check for keys of `crates/core`.

What a file takes in memory is counted while it is read, not guessed from its size: a file of 50 kB could take 1.1 GB. The limit and the turn of large files stand in `crates/office/src/room.rs`, so they hold for every caller.

## Why

- Every form of our own loses what it does not know, such as shapes, macros or the look of a chart.
- The list of parts is where one file can look different to two programs. A reader that refuses everything unusual is safer there than one that accepts much.
- The usual library for ZIP brings random numbers and system calls into a crate that must be pure.

## What would reverse it

Files from real Office that our readers refuse and should not. Then use `quick-xml` for the XML or `zip` for the package. Each stands in one file, so the rest does not change. If most of the work is several people typing in one file at the same time, an editor server is needed instead.
