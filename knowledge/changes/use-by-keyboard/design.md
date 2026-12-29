# Design

## What makes it feel good

| Rule | So |
| --- | --- |
| **It is quicker than the eye** | What a key does on the screen is there in the next picture. A page has 100 ms, as in `open-in-a-window` |
| **It never leaves one alone** | After the first key of a chain, the hint comes after 300 ms. Who knows the chain never sees it |
| **It never hurries** | An open hint waits until a key. Without the hint a chain would need a limit in time, and beginners lose there |
| **It forgets when one turns away** | `Esc`, a click, writing, another page or another window end an open chain, and nothing is done. Otherwise the next letter would do something that nobody expects |
| **It never punishes** | A key that leads nowhere does nothing, and the hint stays and says so. `Z` takes back what can be taken back |
| **It teaches while one works** | `⌘K`, menus and buttons show the key. Who uses a menu three times for one thing sees its key once, below, and never again |
| **It is one language** | First what to do, then with what. Who knows `A` `P` for a page guesses `A` `T` for a task |
| **Nothing jumps** | After `Esc`, or when an entry goes away, the keyboard is where one expects it |

No points, no levels on the screen, and no tour at the start.

## The keys

The first letter means one thing wherever it works. `Y`, `N`, `B`, `L` and `Z` are taken by Today, so adding is `A`, and `N` stays "no".

| Key | Does | |
| --- | --- | --- |
| `⌘K` | finds pages, and does all that the page in front can do | step 1 |
| `↑` `↓` or `J` `K` | moves along a list | 1, 2 |
| `Enter`, `O`, `Esc` | opens, opens beside, goes back to where one was | 1, 2 |
| `C` `E` `R` | comment, edit, rename | 2 |
| `X` | takes this one too, for one act on several | 2 |
| `?` | the keys that work here | 2 |
| `G` then `T` `P` `K` `A` `G` `M` `J` | goes to Today, pages, tasks, agents, the graph, members, the journal | 3 |
| `A` then `P` `T` `F` | adds a page, a task, a property (a field) | 3 |
| `M` then a place | moves the page. The box to find a place opens at once | 3 |
| `S` then `L` `H` `C` | shows the side list, the history, the comments | 3 |
| `.` | the same again, on the entry where the keyboard is | 4 |
| `Q` then `R` | begins to record, and ends it | 4 |
| `Q` then `Q` or a letter | plays the last macro, or the one with this letter. `R` and `Q` are taken, so no macro has them | 4 |

What works today goes on working: `⌘\`, `⌘,`, all keys in a text, and `Alt` with arrows.

`.` repeats a change of a page or a property. It never repeats a yes, a no, or what a macro may not do.

## One list

`doable.ts` holds six things with a name, a sign and a role. The list becomes one file of data that the web app and the server both read, and `doable.ts` reads it too. There is no second one beside it.

| Field | Says |
| --- | --- |
| `id`, `name`, `also` | what it is called, and other words that people look for |
| `keys` | such as `g t` or `mod+k`. `mod` is `⌘` on a Mac and `Ctrl` elsewhere, also in what people read |
| `where` | everywhere, in a list, on a page, on something that waits for a yes |
| `from` | the least role, as today |
| `careful` | a macro stops before it, `.` never repeats it, and a held key counts once |
| `call` | the name of the route in `ROUTES` that does the same, if there is one. The tool and the command of the terminal follow from it, where they exist |

What a command does is not in the list. The part of the app that is on the screen says that it can do it, and takes that back when it goes. So a key never does something to a page that is not there.

One listener on the window takes the keys, after all that is open has heard them. Six of the eight that exist move into it. Two stay and say why: `marks.ts` opens a comment before the editor uses the key, and `first-keys.ts` keeps letters for a page that is not there yet. A check refuses a new one without a reason.

**Checks hold the list right:** no two commands share a key at one place, no chain begins with a key that does something alone there, no macro has the letter `R` or `Q`, each `call` is a route, and each act that needs a person's yes is `careful`.

## When a key does nothing

- Someone writes: in a text, a box to type, or a list to choose from.
- Letters are being put together, as for "đường". The event says so (`isComposing`, or the key `Process`). An input method that is on while nobody writes is tried with Vietnamese and Japanese in a real browser, because a stand-in proves little there.
- A menu or a dialog is open. It has its own keys.
- A key of the browser or the system: `⌘T`, `⌘W`, `⌘N`, `⌘L`, `⌘R`, `⌘1` to `⌘9` stay theirs. So do `Tab`, `Space`, and letters with `Ctrl` and `Option`, which VoiceOver uses.
- A screen reader that reads a page takes single letters for itself, and we never get them. Then `⌘K` still does everything.
- Single letters are off. `⌘K`, arrows, `Enter` and `Esc` work always.

A letter is meant, and not the place of a key, so it is the same on each keyboard. `\` needs `⌥` on a German one, so `S` `L` shows the side list too. On a keyboard without Latin letters, such as a Greek one, the place of the key counts.

On a Mac with its first settings, Tab skips buttons in Safari's engine. With the keys here nobody needs Tab for the main things, and the app for the desktop sets it for itself.

## Moving in a list

One entry has the keyboard, and Tab leads past the list, as the guide for lists of the W3C says. After an entry goes away, the next one has the keyboard. After `Esc`, it is on the entry that one came from.

## Macros

| Question | Answer |
| --- | --- |
| What is kept | the names of commands and what was typed into their boxes, never presses. So a macro still works when a key changes |
| How one sees it | as a list of lines with the names from `⌘K`. A line can be taken out |
| Where it runs | at the page or the entry where the keyboard is |
| What stops it | a command that is `careful`, one that this place does not have, `Esc`, or 50 commands. It says where it stopped and what it had done |
| Whose it is | one person's, in this browser. It has their rights and no others |
| What it is not | work for an agent. Who wants the same thing done each week gives a task or a playbook |

`careful` are a yes, a no, giving or ending a task, sharing, inviting, giving a right, connecting something, and deleting.

## What agents get

| An agent | Uses |
| --- | --- |
| with MCP or the terminal | those: one call is quicker and safer than keys. The list says which |
| in a browser | the key in `aria-keyshortcuts`, and `/keys` as Markdown or JSON |

`/keys` and `factkeep keys` give the same list. It is the same for everyone and names nobody, as `/llms.txt`, which links to it. It says the least role of each command and gives none. The server decides, as for each other request.

## The film

About a minute, with keys only, in the invented company Fernhill of `docs/film`. The pointer is not there at all, and each press is shown at the edge, so that one can follow the hands.

| | A person | Keys | One sees |
| --- | --- | --- | --- |
| 1 | begins the day | `G` `T` | Today, with a report that waits |
| 2 | reads it, and its source beside it | `J` `Enter`, `O` | a page and beside it what it rests on |
| 3 | asks about one number | `C`, words, `⌘Enter` | the comment at its place, and the answer of the agent |
| 4 | says yes | `Y` | the next one comes by itself |
| 5 | does not remember a key | `A`, and waits | **the hint: `P` page, `T` task, `F` property** |
| 6 | gives work to an agent | `T`, words, `⌘Enter` | the task, and the agent begins |
| 7 | puts the same property on four pages | a change, then `J` `.` `J` `.` `J` `.` | four rows change in a beat. This is the picture that people remember |
| 8 | looks at what it all is | `G` `G` | the graph |

The film for 0.3 leaves out step 7, because `.` comes with 0.4. Steps 1 to 6 show the whole promise. `film.mjs` presses real keys already, and needs `⌘`, arrows and Tab. A walk goes the same way and fails if a step needs a pointer, so the film cannot promise more than the app does.

## Weighed and left

| Way | Why not |
| --- | --- |
| Modes, as in Vim | One has to know in which mode one is, and a wrong guess writes into a page or loses words. Chains, `.` and macros give the flow without that |
| Only a better `⌘K` | Good to find a command, slow to use one a hundred times. It is our first step, and not the last |
| Numbers before a key, as `3J` | Few people use them, and `⌘K` finds what is far away |
| A macro as recorded presses | It breaks with the first changed page, and could press a yes |
| A package for keys | The list and one listener are little code, and the hard part, when to do nothing, is ours anyway |

## Risks

- [A letter pressed by mistake does something] → what a single key does can be taken back or only opens something. All else is `careful` or asks
- [Too many keys] → a new key needs a place in the table above and a word of the owner. `⌘K` has the rest
- [The hint covers what one reads] → it stands at the lower edge, and at 375 pixels it is one line
- [Other changes touch the same files] → `decide-in-today`, `make-the-frame-people-can-use` and `open-in-a-window`
