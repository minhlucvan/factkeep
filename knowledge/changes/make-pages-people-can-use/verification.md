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

## Not run

- The walks need a browser and a large build. They are changed with the words, and run at the join.
