# Proposal

## Why

In the first evaluation agents worked as well with plain files as with Factkeep, and read less. So instead of asking every agent to learn our commands, Factkeep should give them files. See [[D-files-are-a-surface]].

The owner said on 25 December 2026: build it for 0.1.

## What Changes

- A project can name **surfaces**: which facts, in which shape, in which folder. For example all facts below `price/` as `out/prices.csv`.
- Three shapes: Markdown pages for reading and searching, CSV tables for spreadsheets and data tools, and JSON for programs.
- Each value stands beside its status, its version, where it comes from, and **whether something it rests on has changed**. An agent that only uses `grep` still sees that a number is stale.
- The files are made again after each write through Factkeep, and with one command. Only files that differ are written.
- A file that someone edited by hand is never overwritten. It is named.

## Capabilities

### New Capabilities

- `file-surface`: what can be written out, what each file must say, and when it is made again

### Modified Capabilities

None.

## Impact

The pure part belongs to `factkeep-core`, the writing to `factkeep-app`, and the project file gets one new part. It needs neither the review app nor tracked folders. The reports of `render-reports` should use the same code for safe output, for escaping and for noticing edits. Out of scope: taking an edit back as a proposed fact, HTML, PDF, spreadsheets with formulas, online documents, and files of a past view.
