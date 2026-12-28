# One page shows how everything in a space hangs together

## Why

A page says what it rests on and where it links to. Nobody can see that for a whole space: what is not connected to anything, what nobody has looked at, and what is out of date because one number changed. The owner wants this page as the main difference to other tools, and approved its design on 29 December 2026.

No address of the server gives the lines of a whole space today. The app would have to open every page.

## What Changes

- **One address, `GET /v1/graph`,** gives the pages, values, tasks, agents, people and mandates of a space or of one place, and the lines between them: rests on, links to, made by, approved by.
- **Each thing says how it stands:** approved, nobody looked yet, a person said no, or waits for a person. Apart from that, it says whether it is out of date, through all levels.
- **A page "Graph" in the app** draws it as a map and as the trace of one thing.
- **It says when it is too much.** Above a fixed number of things it gives none, says how many there are, and a person chooses a place.

## Capabilities

### New Capabilities

- `space-graph`: which things and lines the graph has, how each thing stands, and what happens if there are too many

### Modified Capabilities

- `staleness`: a promise that already holds and is written nowhere. A new version makes things out of date at once, and a yes or a no changes nothing about that

## Impact

- **Owner of the change:** `crates/server` joins the lines of its index with what `crates/team` knows of decisions and tasks. `crates/core` gives the rule that out of date goes through all levels, which it already has. The page is a folder of its own, `web/app/graph`. No new crate, import rule, dependency or style.
- **The index keeps its form.** It already holds what each page rests on and its links as they are written, so no server builds its index anew.
- `docs/openapi.json` gets one address, and `docs/limits.md` the number.

## Not in this change

- **Time.** No date in the question, and no slider. The owner took it out.
- **A view from far** for a space with more things than the most. It has no design.
- **Changing something in the graph.** A yes there is the same yes as on the page.
