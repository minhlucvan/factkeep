# Use the whole app by keyboard

## Why

The owner asked on 29 December 2026 that a person can use the app and the web without a mouse, smoothly enough to show it, and that clear commands and keys also help agents. They added: keys in the way of Vim, with chains and macros that feel good, easy for a beginner, and from simple to complex. **The goal is that it is good to use, and not that it has many keys.**

**Much is there already.** Tab reaches everything, and walks in a real browser test that. `⌘K` finds pages and does six things, `⌘\` shows the side list, `⌘,` opens the settings, `?` shows the keys, `/` and `@` work in a text, and Today takes `Y`, `N`, `L` and `Z`.

**What is missing is speed, a way to learn, and one truth:**

- **Reaching is not using.** From Today to the third task takes many presses of Tab. No key goes to a place, along a list, or does the main thing of a page.
- **`⌘K` knows six things.** Rename, move, duplicate, open beside, comment and answer are only in menus.
- **Nothing teaches the keys.** The sheet behind `?` is written by hand, has seven rows, and leaves out those of Today. It seems to stay shut while the side list is hidden, because its listener lives there. Not tried yet.
- **Eight places listen for keys** on the whole page. They and the sheet can part, and nothing notices.
- **An agent that sees the app in a browser** has to guess what a button does and which key belongs to it.

## What Changes

A person climbs four steps, and each one is complete by itself. Nobody has to know the next one.

| Step | A person knows | And can |
| --- | --- | --- |
| 1. Begin | `⌘K`, arrows, `Enter`, `Esc` | do everything that the page in front can do, by its name |
| 2. One key | the key that stands beside each name in `⌘K` and on buttons | move, open, comment, edit without a menu |
| 3. Chains | two or three keys in a row, such as `G` `T` for Today, `A` `T` to add a task | go and add anywhere. After the first key, **a hint shows which keys can come next** |
| 4. Repeat | `.` for the same again, and macros | do a whole round of work with one key |

- **Chains and no modes.** A key means the same at each place. Who writes, writes. `Esc` leaves the text, and then the keys work.
- **One list of commands.** The keys, `⌘K`, the hint, the menus, the sheet behind `?`, `factkeep` and what agents read come from it. A key that is not in the list does nothing.
- **It answers each press at once:** the key shows at the edge, what it did is marked, and `Z` takes it back where that is possible.
- **Macros** record commands and not presses, can be read as a list, and belong to one person. **A macro never gives a yes, sends a task, shares or deletes.** It stops there, and the person presses.
- **Agents read the same list** as Markdown and JSON, with the call over MCP or in the terminal that does the same. The list gives nobody a right that they do not have.
- **A film without a mouse.**

## Capabilities

### New Capabilities

- `keyboard`: the list of commands, what keys, chains and macros do, when they do nothing, how one learns them, and what an agent can read

### Modified Capabilities

None. What `web-frame`, `web-look` and `team-app` promise about keys stays as it is.

## Impact

- **Owner of the change:** `web/app` for the list and the keys, `web/design` for the hint and for lists that one moves through, `crates/server` for the address of the list, `crates/cli` for showing it
- **The app for the desktop** shows the same pages, so it gets the same keys. A key that works from outside its window belongs to `open-in-a-window`
- **No new tool over MCP.** The descriptions of the tools have 3 characters left of 10,000. The list goes where `manual` already leads
- **Packages:** none

## The owner decides

1. **Are single letters on from the start?** We propose yes, as in Gmail and Linear. They are what makes it fast, and the settings turn them off for people who dictate or whose screen reader needs the letters.
2. **What does `Y` do in Today?** The next table has both ways. We do not choose here. In both, a held key counts once.
3. **Is it in 0.3 or after it?** Steps 1 to 3 are useful without macros, so macros can come later in each case.

| `Y` | For it | Against it |
| --- | --- | --- |
| **Decides at once,** as now. The button says so, and `Z` takes it back | Fast through many small changes. People have it since 0.2 | With many more letters around, one is pressed by mistake more easily, and a yes is what others rely on |
| **Goes to the button, and `Enter` decides** | No yes by one slip | Twice the presses at the place where people decide most. It changes what people know |

## Not in this change

- Keys that each person chooses for themselves, and macros that several people share
- New calls for agents
- Keys in the board of a drawing, besides what it has
