# Each version has its own decision

## Why

A person approved the newest version of an artifact and then refused an older one. The newest one then waited in the inbox again, and the review app showed it as waiting too. A claim still used it. So three places gave two answers.

## What Changes

- The newest decision about a version decides that version. A decision about another version changes nothing.
- Claims, the inbox, the outbox and the review app use this one rule from the core.

## Impact

- Specs: artifact-reviews, agent-tasks
- Crates: core, team, review
