# Verification

## Red

Before the code was there, 29 December 2026:

```text
pnpm test frame/open-tabs   Error: Cannot find module './open-tabs.ts'
pnpm test frame/doable      Error: Cannot find module './doable.ts'
pnpm test settings          Tests  3 failed (3)
                            expected 'factkeep login https://facts.example.…' to be 'factkeep login https://facts.example.…'
                            TypeError: pluginCard is not a function (twice)
```

Part 3, the same day:

```text
pnpm test tasks/people today/going   Error: Cannot find module './going.ts', './people.ts'
pnpm test tasks/asked                TypeError: taskOfWords is not a function
pnpm test frame/plain                Error: Cannot find module './plain.ts'
pnpm test journal rest/activity      Tests  5 failed | 10 passed (15)
                                     expected [ 'You approved sys/steps/f9ab-1' ] to deeply equal [ 'You approved the steps of a page' ]
                                     expected 'writer approved sys/steps/f9ab-1, ver…' to be 'writer approved the steps of a page, …'
                                     TypeError: byDay is not a function
pnpm test rest/activity              Tests  1 failed | 3 passed (4), for what a mandate was asked about
```

pnpm test tasks/people today/going, after the server of the tasks was there: 2 failed. The app offered to drop what waits for a
yes, and to begin a task that is for an agent. `doneToday` was no function.

After the lead had looked at the first form, 5 of 19 tests in `today/going`, `words`, `frame/waiting` and `trust/pages` failed: a
newer version took the place of the one that was read, a missing route was told in words, and the page of the mandates said
its name twice. The test of the mandates failed at a mandate without numbers first, so it proves less than the others.

pnpm test frame/places, for the kinds: 1 failed, `/kinds` was no place and a kind had no row.

`changeInShort` and `isElsewhere` in `today/going.ts` got their tests after the code.

The addresses of before, and what is stored:

```text
vitest app/questions.test.ts app/thing   Error: Cannot find module './rules.ts'
                                         expected undefined to be '/today'
```

Later, yesterday and a task for today: `laterDays` and `dayBefore` were no functions, 2 failed and 21 passed.

No red run was made for the server tests of this step: one app at every address, the page for an address that leads nowhere, and
values by their words (`web.rs`, `day.rs`, `control.rs`). It would have needed a second build of the server. What was seen before the
change, in the running program: `/` showed the board of before, `/settings` showed JSON, and Today said "Black krim".

For the tests of part 1 no red run was kept: they were written beside the code.

## Green

```text
pnpm types   nothing to say
pnpm test    Test Files 122 passed (122), Tests 714 passed (714)
```

In the browser, with the demo space and the server of 0.1, and with a small program before it that gives the new app at every
address: `/`, `/?state=ready`, `/trash`, `/plugins`, `/artifacts`, `/start`, `/settings`, `/w/` of a handbook, a folder, a value,
a page and nothing, two versions side by side, an older version, a yes to a value, and the folder on a dark phone.
The first load was 161,191 bytes of 200,000.

Later, yesterday, "Do it today" and "Not today" were pressed in the browser with invented answers in the shapes of work's def29175,
with the way back of each, and on a phone.

The walks through the new app, on 29 December 2026, with the server of `decide-in-today` and `give-tasks-to-people`. They were red
first, because they still looked for the pages of before: 57 of 75 failed. What was wrong in the app and not in the walk, and is mended:

- What an agent may do was not told before the yes to its handbook.
- A page of HTML, a picture or a file that an agent made was not shown, so a yes could be given without seeing it.
- Two versions of a value side by side did not show the older value.
- `/trash` opened nothing on a phone.
- Enter right after typing in the box to find opened a page of before, and not what was typed.
- The words of a new task were lost when its window closed, and an agent without a login could not be chosen.
- The settings named no folder in an older space, and a task did not say that it begins after another one.
- Titles of Tasks were 38 pixels and not 34 as in the design.

```text
the 75 walks of the frame          73 ok, 2 failed; both were wrong in the walk, and passed after that
pnpm types                         nothing to say
pnpm test                          Test Files 134 passed (134), Tests 782 passed (782)
cargo xtask check                  all ok
openspec validate --strict         Change 'make-the-frame-people-can-use' is valid
```

The first load was 162,964 bytes of 200,000. Later, yesterday, a task for today and "Not today" with its way back were pressed in the
browser against that server.

**Small changes together, what waits for an answer, and a task for a day.** The walk `day::small_changes_come_with_a_tick_each` was
written after the code, so it has no red run for a missing part. Its first run was red because the walk counted wrong: the handbook of
the builder waits in that shop too.

```text
assert!(day.contains("4 things wait for you"))   the page says: 5 things wait for you
```

The older walks `agents::someone_new_comes_in`, `agents::the_page_of_an_agent_begins_with_what_comes_next` and `what_others_wrote_does_nothing`
were red, because they looked for the menu "New", for another name of the box for a task, and for the old list at `/artifacts`.

After that, with the branches of the page and of the server for tasks merged:

```text
79 walks of the frame and of what others wrote    79 ok, in one run
4 walks again after the last merge                4 ok
server tests taking_back and briefs               12 passed; 0 failed
```

**All that a yes covers stands before it.** The walk `a_page_gets_its_yes_where_it_is_read` was red, and it was right: "What waits" said
of a new page only that all of it is new, and offered the yes without its text.

```text
Bean / writer, just now / All of it is new. Nothing stood there before. / Why / Goes to / Touches / Yes
```

Two more gaps of the same kind were found by reading: of a link that leads elsewhere it said "Its values and its words are as before",
and small changes together showed no warning and no source. Now all of it stands there, and the yes can be pressed only after that. The
walk has a new step for the link. Its steps for the text now ask Today and no more the old page, which had a choice "Leave it with its
task" that Today does not have.

```text
81 walks, with this one                          81 ok, in one run
vitest                                           788 passed
first load                                       163,107 of 200,000 bytes
```

After that run, the reader of `page` found two things that the old steps had held and the new ones had not. Today says again what a yes
means, "Yes means that people and agents can rely on this text as it stands here", and a draft on its own page shows its title once. The
walk holds both again. These last steps were written without a build, so they have not run yet.

**The side waits for its pages.** Red first, with a server that answers 503 `behind`:

```text
AssertionError: expected '<ul></ul>' to contain 'Opening your pages…'
```

Now a quiet line says so, and after five seconds it has the sentence of the server. Only a space without pages says "There are no pages
yet." It has web tests, and was not looked at in a browser with a server that prepares its lists.

## After somebody saw it for the first time

"Go on where you were" named one page four times, "Why" said only what had happened, and a phone read of a list that it does not
show. The tests of the first two were red before the change, as shown in the note of `show-the-graph`. The line on the phone is
hidden by a style alone, and was looked at in Chrome at 375 pixels. Pages out of date come from the answer of the graph. Above 2,000
things that names none, and then Today does not either. No walk has run on this.

## Not run

- `cargo xtask verify` as a whole, and the walks of others.
- A red run for the server tests of the addresses (see above).
- Taking a task by the mouse from one column to another. The same move with the menu of a card was not pressed either.
- A screen reader, and any browser but Chrome.
