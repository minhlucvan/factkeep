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

## Not run

- Later, a past day and a task for today against a real server.

- The Rust part of this step: one app at every address, the page for an address that leads nowhere, and values by their words.
  It is written with its tests and was not compiled yet.
- The walks in `walk.js`, `mandates.rs` and `frame.rs` that wait for the pages of before. Those pages are gone, so they will fail
  until they are written anew.

- `cargo xtask verify`, and the walks in the browser. They still expect the names of before.
- A plugin in the running app: the space that was looked at has none.
- Today, the way through what waits, my tasks and the moves of a task against a real server. They were looked at with invented
  answers in the browser, because the server part is built in `decide-in-today` and `give-tasks-to-people`.
- Taking a task by the mouse from one column to another. The same move with the menu of a card was not pressed either.
