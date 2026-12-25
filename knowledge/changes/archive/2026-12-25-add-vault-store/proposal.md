# Proposal

## Why

People already keep what they know in Markdown notes inside Git. Factkeep should read those notes as facts from day one, and write new ones without disturbing anything else in the folder.

## What Changes

- A store over a folder of Markdown notes, with Git as its history. It passes the shared store suite.
- Notes written by hand become facts when their `status` is one we know, or one the folder's settings translate.
- A link from one note to another counts as a source, so a changed source makes the citing note stale.
- A check that names broken links, bad fields and two notes with one key, each with a fix.
- Lists inside notes that the store fills in.

## Capabilities

### New Capabilities

- `vault-store`: how notes become facts, and what the store never touches

### Modified Capabilities

None. The shared `store` promises hold unchanged.

## Impact

Owned by `crates/store-vault`. Its import rule already exists. Out of scope: the command line, reading a public snapshot, branches other than the current one, pushing or pulling, and notes that Git filters rewrite.
