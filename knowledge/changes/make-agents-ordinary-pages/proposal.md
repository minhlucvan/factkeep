# The page of an agent is a page like all others

## Why

On 30 December 2026 the owner said yes to the drawing of the agent pages for 0.4, without the cloud runner. Before that they asked for: agents with a space of their own, pages and files in it, a choice of the program, and an icon for each program.

Looked at on the same day in 0.3.0:

- **An agent has two kinds of pages,** one if a plugin runs it and another if it works in a window. Neither has an icon or a cover that a person can choose.
- **Nobody sees which program an agent runs with.** All of them have the same robot.
- **"New agent" is a window with four ways** and no page.
- **Pages below `agents/NAME` work already,** and nobody finds them, because no list shows them.

## What Changes

- **An agent has an icon, a colour and a cover,** chosen as on each page. Its handbook does not change by that, so its yes stays.
- **The mark of its program** stands on its page, in Members and in the menus. With an icon of its own, the mark sits small in the corner.
- **Members says "New agent",** and that opens an empty page: a name, what it runs with, and what it should take care of. Below that are the ready ones and "One that I already have".
- **Its space stands in the side list** while one is inside, with its pages and folders. A person makes new pages there.

## Capabilities

### New Capabilities

- `agents-as-pages`: what the page of an agent shares with all other pages, and what lies in its space

### Modified Capabilities

None

## Impact

- **Owner:** `crates/contract` for one field beside the page, `crates/server` for giving it, `web/app/agents` for the pages. No new crate and no library
- **Stored:** the views of a place get the format 5, and only where an agent has a look

## Not in this change

- **"Member of" several spaces.** The server cannot hold an agent to it: see `design.md`. The owner is asked.
- **A cloud runner,** and so no choice where it runs
- **Bringing an agent back.** That is `bring-an-agent-back`
- **The marks of other makers.** Until their terms are known, each program has a simple mark of our own, with its name beside it
