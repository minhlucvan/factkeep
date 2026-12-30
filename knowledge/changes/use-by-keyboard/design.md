# Design

## What makes it feel good

| Rule | So |
| --- | --- |
| **It is quicker than the eye** | What a key does on the screen is there in the next picture. A page has 100 ms, as in `open-in-a-window` |
| **It never leaves one alone** | After the first key of a chain, the hint comes after 300 ms. Who knows the chain never sees it |
| **It never hurries** | An open hint waits until a key. Without the hint a chain would need a limit in time, and beginners lose there |
| **It forgets when one turns away** | `Esc`, a click, writing, another page or another window end an open chain, and nothing is done. Otherwise the next letter would do something that nobody expects |
| **It never punishes** | A key that leads nowhere does nothing, and the hint stays and says so. `Z` takes back what can be taken back |
| **It answers** | The bar at the top says what was done, with a button to take it back. A key that does nothing here says so, and names the panel of keys |
| **It keeps the view clean** | No button and no list shows a key. They stand in `⌘K`, in the hint and in the panel. Who does one thing three times with the mouse sees its key once, at the top, and never again |
| **It needs no key** | Each command has something to click |
| **It is one language** | First what to do, then with what. Who knows `A` `P` for a page guesses `A` `T` for a task |
| **Nothing jumps** | After `Esc`, or when an entry goes away, the keyboard is where one expects it |

No points, no levels on the screen, and no tour at the start.

## The keys

The first letter means one thing wherever it works. `Y`, `N`, `B`, `L` and `Z` are taken by Today, so adding is `A`, and `N` stays "no".

| Key | Does | |
| --- | --- | --- |
| `⌘K` | opens the box: what works with the thing in front, then what works anywhere, then pages | step 1 |
| `?` | opens and closes the panel of keys | 1 |
| `←` `→` | go to the area on this side | 1 |
| `Tab` `⇧Tab` | go from button to button, as in any page | 1 |
| `↑` `↓` or `J` `K` | moves inside the area | 1, 2 |
| `Enter`, `O`, `Esc` | opens or presses what is marked, opens beside, goes back to where one was | 1, 2 |
| `Space` | held: looks into an entry until one lets go. A short press leaves it open | 2 |
| `C` `E` `R` | comment, edit, rename | 2 |
| `X` | selects: in a list this entry too, on a page [the part where one was](#selecting-parts-of-a-page) | 2 |
| `G` then `T` `P` `K` `A` `G` `M` `J` | goes to Today, pages, tasks, agents, the graph, members, the journal | 3 |
| `A` then `P` `T` `F` | adds a page, a task, a property (a field) | 3 |
| `H` | hands work to the team. [What is in front goes along](#handing-work-to-the-team) | 2 |
| `M` then a place | moves the page. The box to find a place opens at once | 3 |
| `S` then `L` `H` `C` | shows the side list, the history, the comments | 3 |
| `.` | the same again, on the entry where the keyboard is | 4 |
| `Q` then `R` | begins to record, and ends it | 4 |
| `Q` then `Q` or a letter | plays the last macro, or the one with this letter. `R` and `Q` are taken, so no macro has them | 4 |

What works today goes on working: `⌘\`, `⌘,`, all keys in a text, and `Alt` with arrows.

`.` repeats a change of a page or a property. It never repeats a yes, a no, or what a macro may not do.

## Areas

There are three: the side list, the list, and the open page. One is in front, and its mark is strong. In the others it is pale. In Today, what waits is gone through on a page of its own since 0.3: its list at the left is the list, and the entry beside it is the open page.

| Key | Does |
| --- | --- |
| `←` `→` | go to the area on this side. At the last one nothing moves |
| `↑` `↓` | move from entry to entry in the area |
| `Tab` `⇧Tab` | go from button to button as today, through all areas and out of the app. `Enter` or `Space` presses it |

So everything is reached as before, and the arrows are only faster. In a text, a table, a drawing, a menu, a dialog and the box, the arrows keep the uses that they have there. A screen reader has its own way through the headings and parts, and an area is a named part of the page.

## The box

`⌘K` opens it. It shows what works with the thing in front, with its name, and what works anywhere. Each command shows its key. Then come **pages, tasks and agents,** each below its heading. What has exactly the typed name stands first of all.

Today the box asks `find`, which knows only pages. Agents and people are among them, below "Members", because each has a page. Tasks are not found at all. So the search of tasks is what has to be added on the server, with the same rule as for pages: **whoever may not read something gets the same answer as if it were not there,** and no count tells of it. It also finds commands by everyday words, such as "help", "undo", "approve", "refuse" and "new". They stand in `also` in the list.

Two faults came up when the playable page was made, and each has a scenario: after the box closed, the keyboard was still in its field, so every key was dead. And what was chosen read the words of the box after it was gone.

## The panel of keys

`?` or a small button "Keys" at the top opens it, and the same closes it. It stands at the bottom, three lines high, and makes the page above it smaller. It covers nothing, and **it stays open while one works.** Whether it is open is kept in this browser, as light and dark are.

| Part | Has |
| --- | --- |
| On this page | what works with the thing in front |
| The same everywhere | move, open or confirm, back or cancel, go to the area beside it, look inside, take back, find |
| Go to, Add | the second keys of `G` and `A` |

- Each row can be clicked and does what it says.
- The key that was pressed lights up. Keys that one has used stay marked, so one sees what is still new.
- Arrows stand first. `J` and `K` are named as others for them.
- While one writes, it shows only `Esc` and the key that sends.
- An open chain is shown in the panel if it is open, and in the hint if it is not. Never in both.
- At 375 pixels it is one line that one can move sideways.

## The answer at the top

It stands in the bar at the top and covers no text. It is a message for a screen reader too. "Take back" in it is a button, and `Z` does the same, as does `⌘Z` outside of a text. Inside a text `⌘Z` belongs to the text. **The word about a yes or a no stays when the next key does nothing,** because else nobody notices a yes by mistake.

## Nothing jumps under the hand

A second tester found five faults in the page that one can play, on 29 December 2026. The app gets a test for each before the part with it is built:

| Seen | Rule |
| --- | --- |
| A button moved when the panel of keys changed its height, and "Send back" was not hit | The panel has one height. What changes in it, or in the answer at the top, moves no button of the page |
| Letters that came after that miss decided something | A press that hit nothing leaves the place where one was, and the letters that follow are typing without a cursor |
| A double click on Yes took two entries | An act that takes an entry away takes no second click or press until the next entry stands still. The second press of a double click never counts |
| A button came where another one had been | Where a button was that decides, no other button that decides stands at once. The next entry takes no click for 0.4 seconds. Keys are pressed one by one, so three quick presses of `Y` are three, and a held one counts once |
| A lesson went on after a wrong step | A step is done when its command ran, and not when any key was pressed |

**A lesson has examples of its own.** It begins only when somebody asks for it, with "learn" or "help" in the box. Nothing on an everyday page offers it. It never works on what really waits, because someone who learns presses `Y` to see what happens. The examples exist only in the app, are marked as examples, and send nothing to the server.

## Handing work to the team

On 30 December 2026 the owner said that a person does not pick the agent. Work goes to the team, and the agents take, share and hand over by the handbook. So `H` has no list of agents. Calling agents anywhere, with whole conversations, is the change `talk-to-agents-anywhere` and is not built here.

| Question | Answer |
| --- | --- |
| What opens? | One line at the lower edge, with room for more lines. `A` `T` makes a page of work, as "New task" does, for whoever wants to write more first |
| How does one write it? | In one's own words. The first sentence is the title |
| Who gets it? | The team. Who wants to name somebody writes `@` and a name, as in a comment |
| How does one send it? | `Enter`, once there are words. `⇧Enter` begins a new line |
| What is made? | A task, over `task_assign` |
| Does the result wait? | Yes, so it comes to Today |
| Who sees it? | From the role to work. Others do not have the key, the button or the command |

On a page of work that is not handed over yet, `H` does what its button "Hand over" does, and so does `⌘Enter`. There are not two ways to begin the same work.

**What goes along** is shown in the line, and one can take it out: the page in front, in the version that is seen, or the selected parts with their words, marked as quoted.

**What the agent may change** does not come from this line. A page that goes along gives no right. What is made waits for a yes, and the approved version holds until then. For who wants it narrower, the line has "Only this page and what is below it", which sets `scope`. It is off at first, because much work about a page makes something else, such as a list or a letter. The server refuses what this person may not give, as today.

**Afterwards nobody is moved.** One stays where one was, and the top says "Handed to the team", with a button to take it back, which drops the task. It does not say that somebody has begun: that is so only when an agent takes it.

- **Working:** at the side list an agent has a mark while it holds a task, with the name of the task for whoever points at it or uses a screen reader.
- **Done:** once, when the result waits for a yes, the top says so with "Show it". Several at the same time are one line. While someone writes, it waits until they are done.

## Everything by keys

This is what `team-app` promises, and now two things hold it:

- **A check** reads `web/app` and `web/design`. What can be clicked is a button or a link, and Tab reaches it. Whatever has `tabIndex={-1}` and a click, or a click on another element, needs a line in a list that names the way with keys. On 29 December 2026 there are 315 buttons in the code and seven such places. The entries of open menus and lists go with arrows. The handle and the plus beside a part have the menu with `⌥Enter` and the button below the text. The links in the small drawing of the panel stand in the lists below it. The ground behind the side list has `Esc`.
- **A walk** does a morning with keys only, in the order of the film, and fails if the pointer was used.

The check does not see whether a way with keys is a good one. The walk and the five people do.

## Typing without a cursor

In a try of the playable page, someone typed "why" where no text was, and the `y` approved a price. One press for a yes is what the owner wants, so the letters around it say whether it was meant:

- **A letter that does nothing here pauses all letters** until none came for 0.6 seconds. So in "why" the `w` stops the `y`.
- **A yes, a no or a "later" counts only after 0.7 seconds, or with the next key that has a use.** If a letter without a use comes before that, as in "yes", nothing is decided, and the app says so.

On the screen the entry goes at once, so nobody waits. Only the request to the server waits. The other way, to send it at once and take it back, is worse: an agent or a synced file could follow the yes in between, and the journal would keep a yes and its end that nobody meant. Who leaves the page in this time meant the yes, so it is sent then. If the server refuses it, the entry comes back with the reason, as today. The app says "Approved" only when the server took it. Until then the entry has only left. A no and a "later" go the same way.

"Later" opens the days to choose from since 0.3. The day that one chooses is then the decision. The two times are first guesses. Task 4.3 tries them with five people.

## Writing

Only a cursor in a text means writing. The top says "Writing. Esc when done", and the lists step back. `Esc` never loses a word: a comment or a reason that was not sent stays in its field as a draft, and the page says "Not sent yet" there, and not "Saved". Each field to send something has a button that sends it.

## One list

`doable.ts` holds six things with a name, a sign and a role. The list becomes one file of data, `web/app/commands.json`, that the web app and the server both read. The box, the hint, the panel and the keys come from it, and there is no second one beside it.

| Field | Says |
| --- | --- |
| `id`, `name`, `also` | what it is called, and other words that people look for |
| `keys` | such as `g t` or `mod+k`. `mod` is `⌘` on a Mac and `Ctrl` elsewhere, also in what people read |
| `where` | everywhere, in a list, on a page, on something that waits for a yes |
| `from` | the least role, as today |
| `careful` | a macro stops before it, `.` never repeats it, and a held key counts once |
| `call` | the name of the route in `ROUTES` that does the same, if there is one. The tool and the command of the terminal follow from it, where they exist |

What a command does is not in the list. The part of the app that is on the screen says that it can do it, and takes that back when it goes. So a key never does something to a page that is not there.

One listener on the window takes the keys, after all that is open has heard them. Six move into it. Three stay and say why: `marks.ts` opens a comment before the editor uses the key, `first-keys.ts` keeps letters for a page that is not there yet, and `comments.tsx` looks which words are chosen. A check refuses a new one without a reason.

**Checks hold the list right:** no two commands share a key at one place, no chain begins with a key that does something alone there, no macro has the letter `R` or `Q`, each `call` is a route, and each act that needs a person's yes is `careful`.

## When a key does nothing

- Someone writes: in a text, a box to type, or a list to choose from.
- Letters are being put together, as for "đường". The event says so (`isComposing`, or the key `Process`). An input method that is on while nobody writes is tried with Vietnamese and Japanese in a real browser, because a stand-in proves little there.
- A menu or a dialog is open. It has its own keys.
- A key of the browser or the system: `⌘T`, `⌘W`, `⌘N`, `⌘L`, `⌘R`, `⌘1` to `⌘9` stay theirs. So do `Tab`, and letters with `Ctrl` and `Option`, which VoiceOver uses. `Space` is ours only at an entry of a list.
- A screen reader that reads a page takes single letters for itself, and we never get them. Then `⌘K` still does everything.
- Single letters are off. `⌘K`, arrows, `Enter` and `Esc` work always.

A letter is meant, and not the place of a key, so it is the same on each keyboard. `\` needs `⌥` on a German one, so `S` `L` shows the side list too. On a keyboard without Latin letters, such as a Greek one, the place of the key counts.

On a Mac with its first settings, Tab skips buttons in Safari's engine. The arrows and the box reach the main things there too, and the app for the desktop sets it for itself.

## Moving in a list

One entry has the keyboard, as the guide for lists of the W3C says. After an entry goes away, the next one has the keyboard. After `Esc`, it is on the entry that one came from.

## Selecting parts of a page

**What is there** (read in `web/app/page/editor`, on 29 December 2026):

| Need | There | Missing |
| --- | --- | --- |
| The handle | `grip.tsx`: a press opens a menu with turn into, duplicate, move up and down, delete. Dragging moves one part | It does not select, and moves only one |
| Several parts | `chosen` in `acts.ts` finds all parts that a choice of words touches. `move`, `duplicate` and `remove` take all of them | A choice of whole parts that one sees. `choose` puts only a cursor into a part with words |
| Carrying | `⌥⇧↑` and `⌥⇧↓` move what is chosen. `carry` puts one part anywhere | `carry` for several, and putting back with `Esc` |
| Taking back | the history of the editor, with `⌘Z`. `Several` makes many acts one step | `Z` outside of the text has to ask it |
| Asking an agent about words | `Comment` in the bar over chosen words, with `@` and a name. The agent answers in the thread, and **Put it in the page** adds the answer | It is added at the end of the text, and a comment cannot reach over two paragraphs |

**Selecting**

- `X` leaves the text and selects the part where the cursor was. Again: all below its heading. Again: the whole text. The title and the properties are never in it.
- `↑` `↓` go to another part. With `⇧` they take in more. `Esc` lets go, and one is where one was.
- For the mouse a press on the handle selects the part and opens its menu, as today. With `⇧` it takes in all up to there.
- Below what is selected stands a bar with a button for each act. The panel of keys shows only these. Commands of the page with the same letter, such as `M` and `E`, rest until one lets go.
- It is a choice of the editor, and no second one beside it. So copying and cutting work with it too.

**Acts**

| Key | Does | With |
| --- | --- | --- |
| `I` | asks an agent to change it | a thread on these words, see below |
| `E`, `Enter` | puts the cursor into the first part | the editor |
| `M` | picks it up. `↑` `↓` carry it, `Enter` puts it down, `Esc` puts it back | `move`, with all steps as one |
| `D`, `⌫` | deletes it | `remove` |

Each act is **one** step to take back. `Z` asks the history of the editor as long as the page is open. After that the versions of the page have it, as today. There is no third record. When a page is open and `Z` is pressed, the last thing that this person did there is meant, whether it was in the text or a yes.

**Changing with AI goes the way that a question to an agent goes today:** `thread_begin` on the marked words, naming the agent. No new address, no new kind of work and no new right. So:

- The agent needs what it needs for a question today: it may read this page. It changes nothing.
- The answer stands beside the old text, with what is new marked, and as a thread like any other. It can take minutes. One goes on working meanwhile, and it waits in the thread.
- `Y` puts it in the place of the old words **as a change by this person,** in their editor and with their rights. `N` leaves the text as it is, and the thread is resolved.
- **This `Y` approves no page.** It takes words over, as typing them would. Whether the page needs a yes afterwards is decided as today. So the button says "Take it", and not "Approve".
- If the old words changed meanwhile, nothing is replaced. The app says so and shows both.
- Without an agent who may read the page, the app says whom to ask, as comments do today.

| Weighed | Why not |
| --- | --- |
| A task with a draft (`task_assign`) | Right for a whole page. For one paragraph it brings a claim, a draft and a yes, and the paragraph stands in a copy of the page |
| A brief (`brief_ask`) | It makes new pages |
| `factkeep suggestion` | It tries other words over several results, and only an agent begins it |

**Planned in full on 30 December 2026.** The server gets nothing new, so this works with each agent that answers questions today, and `page-threads` stays as it is.

| Question | Answer |
| --- | --- |
| Which parts is it about? | The comment that begins the thread quotes their words, below a line that says that the answer is to be only the new words. One reads there what was asked, and so does the agent |
| Where does the answer stand? | Right below these parts, as long as the text has exactly these words, and only once. Else the thread stands with the comments, with the old words and the answer, and offers no replacing |
| Whom does it ask? | The agent that is likely to answer first, as when one looks for something and asks. An `@` names another one. Nobody picks from a list |
| When does `Y` take it? | Only while these parts are selected, or by its button. Else `Y` is the yes to the page |
| Where is it not offered? | On a plan, where a comment already changes the plan, and for whoever may not write there |

| Weighed | Why not |
| --- | --- |
| A new kind of place in `crates/contract` for whole parts | A folder that 0.4 wrote could not be read by 0.3, and the words must be sent to the agent anyway |
| Keeping in the browser which parts were asked about | Gone on another computer, and nobody else sees it |

## Macros

| Question | Answer |
| --- | --- |
| What is kept | the names of commands and what was typed into their boxes, never presses. So a macro still works when a key changes |
| How one sees it | as a list of lines with the names from `⌘K`. A line can be taken out |
| Where it runs | at the page or the entry where the keyboard is |
| What is in it | commands, opening an entry, a property, and a move. Where one writes a comment or a text, it opens that and stops |
| What stops it | a command that is `careful`, one that this place does not have, `Esc`, or 50 commands. It says where it stopped and what it had done |
| Whose it is | one person's, in this browser. It has their rights and no others. It goes when they sign out, because the words in it may be about the company |
| What it is not | work for an agent. Who wants the same thing done each week gives a task or a playbook |

`careful` are a yes, a no, giving or ending a task, sharing, inviting, giving a right, connecting something, and deleting.

## What agents get

| An agent | Uses |
| --- | --- |
| with MCP or the terminal | those: one call is quicker and safer than keys. The list says which |
| in a browser | the key in `aria-keyshortcuts`, and `/keys` as Markdown or JSON |

`/keys` and `factkeep keys` give the same list. It is the same for everyone and names nobody, as `/llms.txt`, which links to it. It says the least role of each command and gives none. The server decides, as for each other request.

## The film

About a minute, with keys only, in the invented company Fernhill of `docs/film`. For the README it is a story of its own. It is recorded from the real app, and not from the page that one can play. The pointer is not there at all, and each press is shown at the edge, so that one can follow the hands.

| | A person | Keys | One sees |
| --- | --- | --- | --- |
| 1 | begins the day | `G` `T` | Today, with a report that waits |
| 2 | reads it, and its source beside it | `J` `Enter`, `O` | a page and beside it what it rests on |
| 3 | asks about one number | `C`, words, `⌘Enter` | the comment at its place, and the answer of the agent |
| 4 | says yes | `Y` | the next one comes by itself |
| 5 | does not remember a key | `A`, and waits | **the hint: `P` page, `T` task, `F` property** |
| 6 | hands work to the team | `Esc`, `H`, words, `Enter` | an agent takes it, at the side, and the page is still the same |
| 7 | puts the same property on four pages | a change, then `J` `.` `J` `.` `J` `.` | four rows change in a beat. This is the picture that people remember |
| 8 | hears that it is done | `G` `T`, `Y` | the result waits, and a yes |
| 9 | looks at what it all is | `G` `G` | the graph |

`film.mjs` presses real keys already, and needs `⌘`, arrows and Tab. A walk goes the same way and fails if a step needs a pointer, so the film cannot promise more than the app does.

## Weighed and left

| Way | Why not |
| --- | --- |
| Modes, as in Vim | One has to know in which mode one is, and a wrong guess writes into a page or loses words. We have only writing and not writing, and the cursor and the top show which |
| Keys written on buttons | The owner wants a clean view. The panel, the box and the hint say the same when one asks |
| A sheet of all keys above the page | One has to close it to try a key, and has forgotten it by then. The panel stays open |
| Only a better `⌘K` | Good to find a command, slow to use one a hundred times. It is our first step, and not the last |
| Numbers before a key, as `3J` | Few people use them, and `⌘K` finds what is far away |
| A macro as recorded presses | It breaks with the first changed page, and could press a yes |
| A package for keys | The list and one listener are little code, and the hard part, when to do nothing, is ours anyway |

## Risks

- [A letter pressed by mistake does something] → see [Typing without a cursor](#typing-without-a-cursor). What a single key does can be taken back or only opens something. All else is `careful` or asks
- [Too many keys] → a new key needs a place in the table above and a word of the owner. `⌘K` has the rest
- [Nobody finds `⌘K`, because no button shows it] → the panel has it, and "Keys" stands at the top where one can see it
- [Someone deletes much with `X` `X` `X` `D`] → one press of `Z` brings it back, and the answer at the top says how many parts went
- [The hint covers what one reads] → it stands at the lower edge, and at 375 pixels it is one line
- [Other changes touch the same files] → `decide-in-today`, `make-the-frame-people-can-use` and `open-in-a-window`
