# Use the whole app by keyboard

## Why

The owner asked on 29 December 2026 that a person can use the app and the web without a mouse, smoothly enough to show it, and that clear commands and keys also help agents. They added: keys in the way of Vim, with chains and macros that feel good, easy for a beginner, and from simple to complex. **The goal is that it is good to use, and not that it has many keys.**

**Much is there already.** Tab reaches everything, and walks in a real browser test that. `⌘K` finds pages and does six things, `⌘\` shows the side list, `⌘,` opens the settings, `?` shows the keys, `/` and `@` work in a text, and Today takes `Y`, `N`, `L` and `Z`.

**What is missing is speed, a way to learn, and one truth:**

- **Reaching is not using.** From Today to the third task takes many presses of Tab. No key goes to a place, along a list, or does the main thing of a page.
- **`⌘K` knows six things.** Rename, move, duplicate, open beside, comment and answer are only in menus.
- **Nothing teaches the keys.** The sheet behind `?` is written by hand, has seven rows, and leaves out those of Today. It stayed shut while the side list was hidden, because its listener lived there.
- **Eight places listen for keys** on the whole page. They and the sheet can part, and nothing notices.
- **An agent that sees the app in a browser** has to guess what a button does and which key belongs to it.

## What Changes

**Whoever uses the mouse needs no key.** Each command has something to click, and a key is only a faster way. From there a person climbs four steps, and each one is complete by itself. Nobody has to know the next one.

| Step | A person knows | And can |
| --- | --- | --- |
| 1. Begin | `⌘K`, arrows, `Enter`, `Esc`, and `Tab` as everywhere | do everything that the page in front can do, by its name |
| 2. One key | the key that stands beside each name in `⌘K` and in the panel of keys | move, open, comment, edit without a menu |
| 3. Chains | two or three keys in a row, such as `G` `T` for Today, `A` `T` to add a task | go and add anywhere. After the first key, **a hint shows which keys can come next** |
| 4. Repeat | `.` for the same again, and macros | do a whole round of work with one key |

- **Writing or not, and one sees which.** Only a cursor in a text means writing, and the top says so. There is no other mode. `Esc` leaves the text, and then the keys work.
- **A clean view.** No button and no list shows a key. Keys stand in `⌘K`, in the hint, and in a panel that one opens and that stays open while one works.
- **One list of commands.** The keys, `⌘K`, the hint, the panel of keys, `factkeep` and what agents read come from it.
- **Each press gets an answer:** the bar at the top says what was done, with a button to take it back, or that the key does nothing here.
- **Typing without a cursor decides nothing.** Who types a word where no text is, gives no yes with one of its letters.
- **Macros** record commands and not presses, can be read as a list, and belong to one person. **A macro never gives a yes, sends a task, shares or deletes.** It stops there, and the person presses.
- **Work goes to the team from anywhere** with `H`: say it in your own words, and go on. Nobody has to choose an agent. The owner: "page navigation find agents find tasks, hand a job to agent, basically I want to design a convenient way for user can do everything by keys, and use this as a featured eye catching feature".
- **"Everything by keys" is held by a check,** and by a walk through a whole morning without a mouse.
- **Parts of a page can be selected** with `X`, and then changed with AI, moved or deleted. What an agent wrote is only a suggestion until a person takes it.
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

## What the owner decided

On 29 December 2026, to the question whether steps 1 to 3 go into 0.3 with single letters on and `Y` as one press: "yes, design the commands and keyboard gétures so that it actualy satified users".

1. **Single letters are on from the start.** The settings turn them off for people who dictate or whose screen reader needs the letters.
2. **`Y` in Today decides with one press,** as in 0.2. `Z` takes it back, and a held key counts once.
3. **Steps 1 to 3 were meant for 0.3.** Only the list and the one listener are in it. All else is for 0.4.

How it looks and feels was designed first, as a page that one can play. **On 30 December 2026 the owner said: "the key design is good".** So the app is built as that page shows it. Where 0.3 brought something else since, the design says what holds.

On `Tab` the owner said the same evening: "for example using one command to enter selection and select blocks and edit by ai or delete for example, or tab to a button to click it". So `Tab` goes from button to button as today, and the walk `the_keyboard_never_gets_lost` stays as it is. The arrows to the left and right go from area to area. Selecting parts of a page is a step of its own, part 6 of the tasks.

## Not in this change

- Keys that each person chooses for themselves, and macros that several people share
- New calls for agents, and a new kind of work
- Keys in the board of a drawing, besides what it has
