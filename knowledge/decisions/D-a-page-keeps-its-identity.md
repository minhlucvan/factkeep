---
id: D-a-page-keeps-its-identity
type: decision
date: 2026-12-27
status: proposed
title: The key is an address, and the id is the page
---

# The key is an address, and the id is the page

## Decision

Every fact has an id that the store gives with the first version. The key says where it stands now. A move is a commit that changes the address and adds no version. An old address leads on. If a new page takes it, its versions start above those of the page that left, so a key and a version always name one page.

The id is worked out from the first commit. It stands in no file of a person.

## Why

- The owner accepted the direction on 27 December 2026. People move pages, and today a move costs the history, the comments and every yes above.
- Whatever names a page names a version of it. If the version stays, nothing that names it has to change.
- Facts that exist get their id without a write, in every store.

## What would reverse it

A page must keep its id in a second store, or a store that people need cannot keep a commit without a version.
