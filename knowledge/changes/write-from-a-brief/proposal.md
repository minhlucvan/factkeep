# Write from a brief

## Why

A person who needs a few pages had to know how to cut the work into tasks, name the results and set the places. The approved design begins with their own words: the agent suggests the pages, the person changes the list, and only then something is written.

## What Changes

- **A person says what they need and where,** and which agent shall do it.
- **The agent answers with a list of pages** and writes nothing.
- **The person changes the list.** Then one task writes these pages, as drafts, only below that place.
- **It says before if the agent is off,** so that nobody waits without knowing.
- **Any agent can do it,** over MCP and the command line too.

## Capabilities

### New Capabilities

- `write-from-brief`: from the words of a person to drafts of the pages that they chose

### Modified Capabilities

None.

## Impact

- **Owner of the change:** `crates/team`. The writing uses the drafts of tasks as they are

## Not in this change

- Pages that are written without the person choosing them, and a brief that is given to several agents
