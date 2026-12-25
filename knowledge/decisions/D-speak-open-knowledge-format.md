---
id: D-speak-open-knowledge-format
type: decision
date: 2026-12-25
status: active
title: Read and write the Open Knowledge Format
---

# Read and write the Open Knowledge Format

## Decision

The owner accepted this on 25 December 2026.

We read notes in the [Open Knowledge Format](https://github.com/open-knowledge-format/open-knowledge-format) (OKF) with a ready set of settings for the vault store. We write them as one more shape of a projection, named `okf`, so that every store can give them. Our own words stay. This is not part of 0.1.

| OKF 0.3 | Ours | Today |
| --- | --- | --- |
| `status: stable`, `draft`, `deprecated` | `supported`, `proposed`, `superseded` | works with settings |
| no `status` | counts as `stable` there, is not a fact here | **gap** |
| `stale_after` | `due` | works with settings, but `2026-06-30` is the start of that day there and its end here: **gap** |
| `sources`, a list with `resource` | `evidence`, a list with `source` | **gap**: the note cannot be read |
| `title` in the front matter | the first title in the text | **gap** |
| `verified`, by whom and when | a decision in the review app | not read |
| `generated`, by whom and when | the author, and the recorded date | not read |
| `type`, needed in each note | `type`, only used to find the kind | reading works, writing must add it |
| link to another note | `rests_on`, with an exact version | OKF leaves links with a meaning for later. We keep ours as an extra field, which OKF allows |

Tried on 25 December 2026 with the release build and three invented notes. Our `stale` means that a source has moved. Theirs means that a date has passed, which is our `due`.

A `verified` line is only what a file says. It never becomes an approval here.

## Cost

Four gaps to close in `crates/store-vault`, one shape beside Markdown, CSV and JSON, and tests with the example folders of OKF. No change to the contract. The format is below 1.0 and may still break, so we name the version we support.

## Why

- Google started it, and [version 0.3](https://cloud.google.com/blog/products/data-analytics/introducing-okf-v0-3) came in November 2026. Other tools write it already.
- It is a way in without a change to people's notes, and a way out if they leave us.
- What it leaves out is what we do: exact versions, and a warning when one moves.

## Smallest proof

One example folder of OKF is read with no line changed. One fact is corrected, and a tool for OKF still accepts the folder.

## What would reverse it

The format is given up, or a new version makes links with exact versions impossible.
