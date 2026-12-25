# Proposal

## Why

A fresh reviewer tried to break the task engine. No task was finished twice and no lock was held twice, but one bad task stopped everyone, a push did not look at the locks of what it wrote, and an approval in the review app did not count. The web app and the server also need a few answers that the engine does not give yet.

## What Changes

- A task that cannot be started is shown as waiting, and nobody else is held up by it. A fact that cannot be read is named in what changed.
- A lock stops every write to its key that does not come from the task that holds it, also a plain one.
- An approval is its own act on one exact version. An agent works with its newest approved version, and with an older one if a person takes the newest back.
- Requests have limits. An agent cannot get around the brakes by leaving out where a task comes from.
- A person's inbox says what waits for them. The board can be filtered by who asked, and an artifact can say which task made it.
- Tasks and locks cannot be changed as plain facts.

## Capabilities

### Modified Capabilities

- `agent-tasks`: all of the above
- `store`: what changed also names what cannot be read
- `changing-facts`: tasks and locks are left to the team

## Impact

`crates/contract`, `crates/core`, `crates/app`, `crates/team`, and `changed` in the stores. No stored format changes.
