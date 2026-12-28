---
id: D-names-in-every-alphabet-we-can
type: decision
date: 2026-12-26
status: proposed
title: The server makes a plain name from a typed one with unicode-normalization
---

# The server makes a plain name from a typed one with unicode-normalization

## Decision

`factkeep-server` may use the crate `unicode-normalization`. It uses it in one place: the page that makes a space turns "Zoë Đặng" into `people/zoe-dang`. No other crate of ours may use it.

## Why

- A name in a key has only the letters a to z. A person types their name as they write it, and should not be refused for an accent.
- A table of our own would miss letters, and Vietnamese alone has more than a hundred with marks.
- The crate was in `Cargo.lock` before, because another one needs it. So nothing new is downloaded.

## What would reverse it

People choose the name in their key themselves, or a key may have letters of every alphabet.
