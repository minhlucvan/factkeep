# Close what the second review found

## Why

A second review of the task engine found seven more holes. Two of them are fixed already, because they stopped a running program. This change closes the others, and adds what the web app needs before it can write its reviews through the team.

## What Changes

- Someone could pass the limit on depth by dropping a task before asking. Honest instances with the same name were stopped instead, and a guessed parent was stored as if it were true.
- An answer of a person took away a task before it that nobody could read.
- The command line and the MCP server wrote past a lock.
- A key could have millions of characters, and a push any number of changes. Its time grew faster than their number.
- A plain write could guess the version of a lock. The limit of unfinished tasks did not count what another program had asked for.
- Tasks of one request are claimed and listed in the order asked, not by name.
- A task cannot end with nothing and without a word.
- A person can settle a comment and refuse with an open comment, and a review can name what must not have moved.

## Impact

- Specs: agent-tasks, store
- Crates: contract, core, app, team, conformance and the stores
