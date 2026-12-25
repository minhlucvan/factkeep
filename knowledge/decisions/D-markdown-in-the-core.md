---
id: D-markdown-in-the-core
type: decision
date: 2026-12-25
status: active
title: The core reads Markdown
---

# The core reads Markdown

## Decision

`crates/core` may use `pulldown-cmark`. It turns a document into plain blocks of text and tables, and finds places in them. It writes no HTML.

## Why

- A comment or a citation must be found at the same place by the app, the command line and every language. Two readers would disagree on odd tables.
- The crate does no input or output, so the core stays pure.

## What would reverse it

The vault store or a binding needs a different reader, or this one makes the core too large for a binding. Then move blocks and places into a crate of their own.
