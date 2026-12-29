# Design

## One list

`doable.ts` already holds six things with a name, a sign and a role. It grows into the list, and does not get a second one beside it.

| Field | Says |
| --- | --- |
| `id`, `name`, `also` | what it is called, and other words that people look for |
| `keys` | such as `g t` or `mod+k`. `mod` is `⌘` on a Mac and `Ctrl` elsewhere |
| `where` | everywhere, in a list, on a page, on something that waits for a yes |
| `from` | the least role, as today |
| `call` | the tool or command that does the same without the app, if there is one |

What a command does is not in the list. The part of the app that is on the screen says it can do it, and takes that back when it goes. So a key never does something to a page that is not there.

One listener on the document takes the keys. The five that exist move into it, and a check refuses a new one outside of it, unless the line says why.

## When a key does nothing

- Someone writes: in a text, a box to type, or a list to choose from.
- Letters are being put together, as for "đường". The event says so (`isComposing`).
- A menu or a dialog is open. It has its own keys.
- A key of the browser or the system: `⌘T`, `⌘W`, `⌘N`, `⌘L`, `⌘R`, `⌘1` to `⌘9` stay theirs.
- After `G` no letter came for a second and a half.

A letter is meant, and not the place of a key, so it is the same on each keyboard. `\` needs `⌥` on a German one, so the side list also gets `[`.

## Moving in a list

One entry has the keyboard, and Tab leads past the list, as the guide for lists of the W3C says. After an entry goes away, the next one has the keyboard. After `Esc`, it is on the entry that one came from.

## What agents get

| An agent | Uses |
| --- | --- |
| with MCP or the terminal | those. The list names the call beside each command |
| in a browser | the key in `aria-keyshortcuts`, and `/keys` as Markdown or JSON |

`/keys` is the same for everyone and names nobody, as `/llms.txt`. It gives no right that a login does not have.

## The film

A walk goes through one story with keys only: Today, a report that waits, its source beside it, a comment, a yes, a new task for an agent, its work arriving, the graph. The pointer is not there at all, and each press is shown at the edge. The walk fails if a step needs a pointer, so the film cannot promise more than the app does.

## Weighed and left

| Way | Why not |
| --- | --- |
| Only a better `⌘K` | Two presses and some typing for each step. Good to find a command, slow to use one a hundred times |
| A package for keys | The list and one listener are little code, and the hard part, when to do nothing, is ours anyway |
| Keys as in Vim, with modes | Few people know them |
