# Use the whole app by keyboard

## Why

The owner asked on 29 December 2026 that a person can use the app and the web without a mouse, smoothly enough to show it, and that clear commands and keys also help agents to use the app.

**Much is there already.** Everything can be reached with Tab, and walks in a real browser test that. These keys exist: `⌘K` finds pages and does six things, `⌘\` shows the side list, `⌘,` opens the settings, `?` shows the keys, and `/` and `@` work in a text.

**What is missing is speed and one truth:**

- **Reaching is not using.** From Today to the third task takes many presses of Tab. No key goes to a place, along a list, or does the main thing of a page.
- **`⌘K` knows six things.** Rename, move, duplicate, open beside, comment and answer are only in menus.
- **The list of keys is written by hand** in `me.tsx`, beside the code that listens in at least five other files. The two can part, and nothing notices.
- **An agent that sees the app in a browser** has to guess what a button does and which key belongs to it.

## What Changes

- **One list of commands.** Each has a name, a key, who may use it and where it holds. The keys, `⌘K`, the menus and the sheet behind `?` all read it. A key that is not in the list does nothing.
- **Go to a place with two letters:** `G` then `T` for Today, `P` pages, `K` tasks, `A` agents, `G` the graph.
- **Move in every list the same way:** `J` and `K` or the arrow keys, `Enter` opens, `O` opens beside, `Esc` goes back to where one was.
- **Do the main things:** `C` new page, `N` new task, `E` edit, `R` rename, `M` move, and comment and answer.
- **`⌘K` does all that the page in front can do,** and shows the key beside each name. So one learns the keys by using the app.
- **A yes stays careful.** `Y` only goes to the button for the yes. A second press of `Enter` says it, and a held key counts once.
- **Agents read the same list.** Each control says its key to a screen reader and to a program in a browser (`aria-keyshortcuts`), and the list has an address in Markdown and JSON. Where a command has a call over MCP or in the terminal, the list names it, because that is the better way for an agent.
- **A film without a mouse,** recorded from a walk, so that it can be recorded again when the app changes.

## Capabilities

### New Capabilities

- `keyboard`: the list of commands, what keys do, when they do nothing, and what an agent can read

### Modified Capabilities

None. What `web-frame` and `web-look` promise about keys stays as it is.

## Impact

- **Owner of the change:** `web/app` for the list and the keys, `web/design` for lists that one moves through, `crates/server` for the address of the list
- **The app for the desktop** shows the same pages, so it gets the same keys. A key that works from outside its window belongs to `open-in-a-window`
- **Packages:** none

## The owner decides

1. **Single letters, as in Gmail and Linear,** are what makes it fast. They can be turned off in the settings, because they get in the way of some people who dictate or use a screen reader. We propose that they are on.
2. **Whether `Y` and `Enter` may give a yes at all.** We propose it, with the two presses above. The other way is that a yes always needs Tab and `Enter`.

## Not in this change

- Keys that each person chooses for themselves
- New calls for agents. They have MCP
- Keys in the board of a drawing, besides what it has
