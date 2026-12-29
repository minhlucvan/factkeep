# One thread for comments and questions

## Why

Comments to people and questions to agents were two things in two places, a comment had no reply, and only one who may approve could close it. The approved design has one thread for both.

## What Changes

- **A thread begins on a page or on marked words,** and has replies.
- **To name an agent asks it.** It does what a question does now, and its answer is a reply with its sources.
- **To name a person shows them the thread** in Today until they reply or it is resolved.
- **A thread is resolved and opened again.** A reply opens it too.
- **Old comments and questions are threads** without being written anew.

## Capabilities

### New Capabilities

- `page-threads`: threads on pages, with people and agents in them

### Modified Capabilities

None. A refusal still rests on open comments, and what questions promise in `start-with-one-line` stays.

## Impact

- **Owner of the change:** `crates/team`. The shapes are in `crates/contract`
- **The old addresses** `page.comment`, `page.settle` and `question.*` stay
- **Nothing stored changes its form.** A comment gets optional fields

## Not in this change

- Reactions, changing or deleting a comment, and mail
