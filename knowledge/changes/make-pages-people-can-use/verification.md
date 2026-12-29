# Verification

Each task adds its own `###` below these headings.

## Red

### The window for a new page, from 1.1

```text
$ pnpm exec vitest run app/new-page
Error: Cannot find module './new-page-window.tsx' imported from web/app/new-page.test.tsx
Test Files  1 failed (1)
     Tests  no tests
```

### The line of state and the box, from 2.1

```text
$ pnpm exec vitest run app/page/state
Error: Cannot find module './state.tsx' imported from web/app/page/state.test.tsx
Test Files  1 failed (1)
     Tests  no tests

$ pnpm exec vitest run app/page/above
× a value that has no property says too what it was and what it is
Received: "Out of date. Milk, which it rests on, has changed. Still rightNo, something is wrong"
     Tests  1 failed | 13 passed (14)

× the answers are there as long as nobody writes a note
AssertionError: expected undefined to be defined
     Tests  1 failed | 14 passed (15)
```

The picture of a page that waits showed the last one before any test did: the box had no buttons.

### Properties and the window of a value, from 2.2

```text
$ pnpm exec vitest run app/page/value app/page/rows
Error: Cannot find module './value.tsx' imported from web/app/page/value.test.tsx
× who wrote a value stands at the end of its line, and a press there opens its window
AssertionError: expected 'Stock 310 + Add a property' to match /^Stock 310 stock, /
× a value that is a page is a link, also for who may change it, and a pen beside it changes it
     Tests  2 failed | 1 passed (3)
Error: Cannot find module './of-name.tsx' imported from web/app/page/rows.test.tsx
     Tests  no tests
```

### The panel, from 2.3

```text
$ pnpm exec vitest run app/page/panel
Error: Cannot find module './panel.tsx' imported from web/app/page/panel.test.tsx
     Tests  no tests

× a page that only a property names is a link too, once and not the page itself
× the small graph has the page in the middle and no two others on one spot
     Tests  2 failed | 3 passed (5)
```

### A row beside its table, from 2.4

```text
$ pnpm exec vitest run app/folder/beside
Error: Cannot find module './beside.ts' imported from web/app/folder/beside.test.ts
     Tests  no tests
```

In the browser it did not open in a folder where nobody has written yet: `["?beside=varieties%2Fblack-krim","",5]`, with no page beside. The walk `a_row_opens_beside_its_table` holds that.

## Green

### The window for a new page, from 1.1

```text
$ pnpm exec vitest run app/new-page app/page/new
Test Files  2 passed (2)
     Tests  9 passed (9)
```

### The line of state and the box, from 2.1

```text
$ pnpm exec vitest run app/page/state app/page/above
Test Files  2 passed (2)
     Tests  20 passed (20)
```

### Properties and the window of a value, from 2.2

```text
$ pnpm exec vitest run app/page/value app/page/rows
Test Files  2 passed (2)
     Tests  9 passed (9)
```

The server does not name a writer yet. The tests and the pictures use the answer that the change `tell-who-wrote-a-value` has as its example.

### The panel, from 2.3

```text
$ pnpm exec vitest run app/page/panel
     Tests  5 passed (5)
```

The graph of the server does not know a link that stands in a property. The page adds its own, so "This page links to" is whole. "Pages that link here" lacks such pages until the server counts them.

### A row beside its table, from 2.4

```text
$ pnpm exec vitest run app/folder/beside
     Tests  3 passed (3)
```

### Threads, from 3.1

```text
$ pnpm exec vitest run app/page/threads
Error: Cannot find module './threads.ts'
$ pnpm exec vitest run app/page/comments
Error: Cannot find module './comments.tsx'

$ pnpm exec vitest run app/page/threads app/page/comments
     Tests  14 passed (14)
```

The server has no threads yet. The tests and the pictures use invented answers in the shapes of the change `talk-in-one-thread`. In the real app, by the keyboard alone: choose words, "Comment", write, Enter, and the thread stands at the words with the keyboard in "Reply". Escape goes back, and Alt and Enter in the marked words open it again.

The tests of the old box, which took a name out of the question and refused an empty one, went away with the box. Those of the names in a comment stand in their place.

### Parts and tabs, from 3.2

```text
$ pnpm exec vitest run app/folder/shown app/page/editor/adding app/page/tabs
Error: Cannot find module './shown.ts'
Error: Cannot find module './adding.ts'
Error: Cannot find module './tabs.tsx'

$ pnpm exec vitest run app/page/editor/adding
 FAIL  a tab with nothing in it > still has a line, and the next words land in it
 FAIL  a tab with nothing in it > gets a line when someone opens it, and nobody who only reads makes one

$ pnpm exec vitest run app
     Tests  612 passed (612)
```

The second pair came from the real app: whoever deleted all of a tab and went on had no line, and the next words went nowhere. Now each tab has one.

The server of this branch does not give parts or tabs yet, and does not know a question for one kind. Both come with the change of the kinds. The pictures use invented answers. In the real app, by the keyboard alone: "/ta", Enter, and the tasks stand in the text with the cursor below. One undo takes them away. A new tab gets its name, its text is there after a reload, and "Take the tab away" leaves the text below a heading. An address with the name of a heading opens the tab in which it stands.

### The brief, from 1.2

```text
$ pnpm exec vitest run app/brief
Error: Cannot find module './brief.ts'

$ pnpm exec vitest run app/brief app/new-page
     Tests  11 passed (11)
```

The server has no briefs yet, so the window leaves the box out until `GET /v1/briefs` answers. The server part of `write-from-a-brief` has that address since `def29175`, and the two have not run together. The pictures use invented answers in the shapes of `write-from-a-brief`. In the real app: ask by the keyboard, load the page again, find the suggestion in "New page", tick one off, add one, close and open the window with all of it still there, let it write, and take it back with an undo that gives the words back.

Those pictures ask for pages that go into no other page. The real server refuses that, because the place has to be there. The window now says so before it sends anything, and keeps the words:

```text
$ pnpm exec vitest run app/brief
TypeError: whyNoPlace is not a function
      Tests  1 failed | 5 passed (6)
```

The design has a line "Tasks" in the list. A brief can only name pages, so the line is left out.

### Kinds, from 1.3

```text
$ pnpm exec vitest run app/page/kind app/new-page app/page/new
TypeError: startsOf is not a function
TypeError: Cannot destructure property 'parts' of 'KINDS[kind]' as it is undefined.
 Test Files  3 failed (3)
      Tests  5 failed | 7 passed (12)

$ pnpm exec vitest run
     Tests  756 passed (756)
```

The server of this branch knows no kinds, so the pictures and the walk by the keyboard use invented answers in the shapes of `make-kinds-of-pages`: a property for all varieties, a refusal that leaves the typed name in its box, "Take off" and its undo, and 140 for a value that goes from 0 to 100. Not tried with the real server.

Two things of the design are left out. "A file" waits until the app can take one. A no without words, beside "Send back with a note", is refused by the server: a no needs words, so "No" asks for them.

### What was found when the page was looked at

```text
$ pnpm exec vitest run app/page/state app/page/rows app/page/unknown
      Tests  7 failed | 8 passed (15)
$ pnpm exec vitest run app/page/inside
      Tests  1 failed | 4 passed (5)

$ pnpm exec vitest run
      Tests  762 passed (762)
```

The width, the lines of the table, the search as a sign and the folder beside the table were looked at in the real app. The folder beside has no test of its own yet. The words after a version is brought back whose values do not fit have never been seen, because the server of this branch does not send them.

### With the server of the other parts, 29 December

One build of `7913c34a`: the frame, the work for people and this change. The app was built into the program first with `cargo xtask app`. Each walk ran alone, two at a time.

```text
168 walks: 147 ok, 21 FAILED
```

All walks of folders, reading, writing, holding, news, the graph, the parts, the editor and the steps passed. The others wait for words and addresses of the frame, or are its own to look at. Two were not: `the_whole_journey` passed after one old line was changed, and `what_others_wrote_does_nothing` found a style on each line in the contents of a page. That is mended, and it now stops at `/artifacts`.

What walks found in these pages, and what is mended:

- A page marked as wrong, superseded or disputed did not say so (`marked.test.tsx`, red first).
- A row of a table was cut on a phone, and links and buttons were less than 22 pixels high.
- The part with the editor was 206 kB packed, of 160 allowed. It is 148 kB.

```text
$ cargo test -p factkeep --test server        (on 92ad57b4, whose last change to the style was not in the build)
669 passed; 2 failed; 172 ignored
$ cargo test --workspace, without that one
3145 passed; 1 failed
$ cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --check, cargo xtask check, openspec validate --all
no finding
```

`described::a_program_without_a_key_reads_it` and `openapi::it_is_the_stored_one` fail because `docs/openapi.json` was not made anew after the join. `mcp_find::the_index_says_which_facts_fit` failed once with "no such table: says" and passed three times alone.

A space that 0.1.0 made opens with all of its pages, versions, its comment, the reason of a no, its trash and its task (`made_by_0_1.rs`). The test passed at once, so it was never red.

### A brief without a place, and a name that comes late

Red first:

```text
$ pnpm exec vitest run app/brief app/new-page
TypeError: questionOf is not a function
TypeError: homeOf is not a function
AssertionError: expected [ [ 'shop' ] ] to deeply equal [ [ 'shop', …(1) ] ]
      Tests  4 failed | 10 passed (14)

walk::asked::pages_are_asked_for_without_a_place
  the page says: "Choose at the top where the pages go. An agent writes only in a place that is there."
walk::writing::a_name_begun_before_the_list_is_there_is_offered_when_it_comes
  this never came: document.querySelector('.ats')?.innerText.includes('ben')
```

The second walk looked for "ben", and the list says "Ben". No list stood on the page in the red run, so it was red for the right reason too.

Then, on `fbe6a4ad` with the frame `774111a0` and the work `b118f552`:

```text
$ pnpm exec vitest run
      Tests  784 passed (784)
170 walks: 166 ok, 4 FAILED
```

The first walk also found that a box to tick was 17 pixels wide in the list of suggested pages. Its label is pressed now too. The four that fail stand on Today, on Members and on the page of an agent, and at the old address `/artifacts`: `a_page_gets_its_yes_where_it_is_read`, `someone_new_comes_in`, `the_page_of_an_agent_begins_with_what_comes_next`, `what_others_wrote_does_nothing`.

```text
$ cargo test -p factkeep --test server
670 passed; 4 failed; 174 ignored
```

- `shapes`: the sample of a day had no `aside`. Mended, and it passes.
- `taking_back::a_day_that_is_over`: `today/past?offset=420` is refused with 400, `invalid type: string "420", expected i32`. A fault of the server, for the work to mend.
- `taking_back::a_task_is_taken_for_a_day`: the test calls `task.make`, which is no action. For the work too.
- `described::a_program_without_a_key_reads_it`: `docs/openapi.json` is made anew at the join.

### A value that was refused, and what a page rests on

Four faults that were seen while recording an older program. Red first:

```text
$ pnpm exec vitest run app/folder/saving client/wire app/page/above
Error: Cannot find module './saving.ts'
 FAIL  client/wire.test.ts > a value that does not fit says only what fits
 FAIL  app/page/above.test.tsx > what moved under a page is called by its title
Received: "Out of date. Black krim, which it rests on, has changed. ..."
      Tests  2 failed | 24 passed (26)

$ pnpm exec vitest run
      Tests  795 passed (795)
```

- A property above a text said only what fits already. A value saved by the other way still brought the address of the page along. Now no refusal of a value does, and it says what to do.
- Leaving the box sent the refused value again, so a press on "Close" brought the words back.
- Nothing took the words away once the right value was saved.
- What moved under a page has its title, if this person may read it.

Tried with a real mouse and keys in the built app, with an invented refusal in the shape of `make-kinds-of-pages`: 960 refused, closed, a press elsewhere (nothing was sent), 96 saved (the words were gone), 500 left with a press elsewhere (refused, and the keyboard was back in the box), Escape. No walk ran on this.

### Several links in a property, and "a new page" in Today

Red first:

```text
$ pnpm exec vitest run app/today/going app/page/kind
 FAIL  app/page/kind.test.tsx > each of several links stands in one piece, with the comma behind it
 FAIL  app/today/going.test.ts > only what was not there before is a new page
Expected: "changed"
Received: "a new page"
      Tests  2 failed | 25 passed (27)

$ pnpm exec vitest run
      Tests  835 passed (835)
```

- Each link and each comma was a box of its own in one row, so all were squeezed side by side. Measured in the built app with four invented links, at 1360, 1000 and 390 pixels and beside a table: no name of the four is on two lines. A word longer than the line is still cut.
- `before` in the answer of `/v1/today/one` is the approved version, and not the earlier one. The version says whether there is an earlier one, and `place` that it is a draft. Only the tests looked at the words in Today, and no walk ran.
- Not told apart: a page written anew at an address that another page left goes on with the numbers of that one, so it is called "changed".

### A row of Today keeps its reason

The change stood in the place of the reason as soon as the details came. Red first, one test for each kind (some of the 13):

```text
$ pnpm exec vitest run app/today
 a draft                  Expected: "writer finished it. It goes to Trials / 2026 / Week 48"  Received: "a new page"
 what a mandate stopped   Expected: "writer changed it, and it waits: it moved by 40 percent, ..."  Received: "changed"
 a rule                   Expected: "writer wrote this for all agents. Is it right?"  Received: "a new page"
 a page of a folder       Expected: "It changed in the folder shop, after a yes"  Received: "changed"
 a page from the trash    Expected: "writer moved it to the trash"  Received: "340 → 310"
      Tests  13 failed | 29 passed (42)

$ pnpm exec vitest run
      Tests  846 passed (846)
```

- The reason stays as it was, and what changed since the approved version is added behind it. A page from the trash gets nothing added.
- That a result is a new page, or changed one, is known from the start, so it stands in the reason.
- A draft without a place was taken for a page that was there before. Its address says what it is.
- Seen in the built app with seven invented rows whose details came 1.5 seconds later.
- Two steps of `walk.js` have the new words, and one waits for the text of the page. They did not run here.

### The first seconds of a new page, and one quiet line

Somebody who had never seen the app tried it (points 1 to 4 of that list). Red first:

```text
$ pnpm exec vitest run app/page
 first-keys.test.ts, lines.test.ts     the modules did not exist
 writing.test.ts, acts.test.ts, links.test.ts   failed
$ pnpm exec vitest run app/page/above.test.tsx app/page/state.test.tsx
      Tests  10 failed | 17 passed (27)
$ pnpm exec vitest run app/comparing
 FAIL  a link in a text is told by the title of its page, unless only a part of it changed

$ pnpm exec vitest run
      Tests  862 passed (862)
```

Tried in the built app on the demo company, with real keys and presses:

- "Open day", Enter, "Bring tea" typed at once after the press: a title and a line, also with 400 ms more on the way. The same with a meeting and a decision.
- A press in the gap and one below the text write into lines there. A bare press saves nothing.
- A to-do that ends in a link is 56 pixels high before and after a reload. It was 105 after it.
- The order for spring says "Out of date: Red Kuri changed, Grams left 310 → 140." on one line of 29 pixels, and on a phone the answers stand below it. This is with the answers of the server of `3b6cbac5`. "See what changed" on Red Kuri shows "Grams left", then and now, and no line of the file.
- A letter made of two keys (a dead key) that is typed before the title is there is not kept.

The walks have the new words and one new walk, `what_one_types_at_once_is_the_title_and_then_the_text`. Session work ran it: green in 33 rounds and red in one, where " all" stood before "What we decided". The cause was in the page: it looked where a press is when the button came up, and something above the text had grown since it went down. Forced in the built app:

```text
$ node s1.mjs      (the page moves by so many pixels while the button is down)
before    0 We met all    34 We met | allWhat we decided    -34 We met all
after     0 We met all    34 We met all                     -34 We met all

$ pnpm exec vitest run app/page/editor/lines.test.ts
TypeError: PressBeside is not a constructor
      Tests  1 failed | 3 passed (4)
$ pnpm exec vitest run
      Tests  870 passed (870)
```

The walk moves the page itself now. In this form it was neither built nor run.

## Not run

- `cargo xtask verify` as a whole. Its parts ran one by one, as above. It cannot pass before the join has the built app and `docs/openapi.json`.
- Kinds with the real server. Their branch is not in this one.
- A brief with a real agent. In the walk the test does what an agent does, over the real server.
- The row of a brief on Today. The window can be opened from it, and the frame draws it.
