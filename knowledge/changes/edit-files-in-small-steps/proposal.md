# Change a page in small steps

## Why

An agent that changes one line of a page must send the whole page again. That is slow, and every other line can change by mistake. Office and PDF files are stored as "some bytes", so a computer does not know what to open them with.

The owner decided on 27 December 2026 that a real Office file stays the original, and that this first step goes into release 0.1.

## What Changes

- **An agent names old words and new words.** The old words must stand on the page exactly once. Several edits go in one call, and all of them are written or none.
- **It names the version that it read.** If there is a newer one, nothing is written, and the answer names that version.
- **The answer is short:** the new version, and what changed in which line.
- **Excel, Word, PowerPoint and PDF files have their correct type** when they are stored and when they are downloaded.

It works for pages in Markdown and HTML, and for tables in CSV.

## Capabilities

### Modified Capabilities

- `artifacts`: small edits, and the type of a file
- `team-commands`: `factkeep artifact edit`

## Impact

`crates/team` owns the rule: an edit becomes a push, so all that holds for a push holds here. `crates/contract` gets the list of types. `crates/cli` gets one command. `POST /v1/team/push` gets two optional fields, `edits` and `dry_run`. No new crate, dependency or setting, and nothing stored changes its form.

## Not in this change

- **Reading or changing an Office file or a PDF.** They stay downloads, and nothing here opens them.
- **The tools over MCP.** Their words take 9,997 of the 10,000 characters allowed. So this stays out for release 0.1. The reason is in `design.md`.
- The editor in the browser, which has its own way to save.
- A new page. An agent hands that in whole.
