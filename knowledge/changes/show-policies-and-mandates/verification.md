# Verification

Each task adds its own `###` below these headings.

## Red

### The fixed rules and the days of a policy, from 1.2

The tests ran against functions that gave nothing.

```text
$ cargo test -p factkeep-core --lib -- fixed:: power:: holds::
Handbook has no words
test result: FAILED. 8 passed; 8 failed
```

### Refused in the words of the rule, from 1.2

An agent whose key says `manage` tried each rule. Moving was refused before too, but in words that no list has.

```text
$ cargo test -p factkeep-team --test fixed
MoveApproved is refused in other words: this is not allowed: `yes` has the yes of a person, so an agent does not move it.
Handbook is refused in other words: this is not allowed: `free` would leave or enter `handbook/a`, a place that agents work by
test result: FAILED. 2 passed; 4 failed; 3 ignored
```

The two that passed at once show what was so before: a newer version of an agent counts only after a yes.

### The answer for the page, from 1.1 and 1.3

Against the server of before, which has no such address.

```text
$ cargo test -p factkeep --test server -- trust:: shapes::
test result: FAILED. 0 passed; 9 failed
  left: 404
 right: 200
```

With the answer, an agent was still refused in other words, because the look at the role comes before the action:

```text
/v1/do/key.add is refused in other words: your key may only work, and this needs manage: ask for a key that may manage
```

### The words of the page, from 1.4

```text
$ pnpm exec vitest run app/trust
Tests  7 failed (7)
```

### More pages, and Filter, Sort and New

```text
$ cargo test -p factkeep --test server -- trust::what
trust::what_is_not_named_is_counted: left: Number(0), right: 1
$ pnpm exec vitest run app/trust/words.test.ts
Tests  3 failed | 7 passed (10)
TypeError: wantedIn is not a function
```

### Taking back what the person saw, and what one mandate left, from 2.4

The tests ran before the rules were there, over memory and SQLite.

```text
$ cargo test -p factkeep-team --test control
test result: FAILED. 22 passed; 6 failed; 14 ignored
more_was_accepted_since_they_looked:  left: (true, 15, CommitId(14))  right: (true, 12, CommitId(14))
one_changed_since_they_looked:        done: true
what_one_mandate_left:                left: []  right: ["shop/market/far", "shop/market/near/both"]
```

### The other tests of parts 2 and 3

The tests for 2.1, 2.2, 2.3 and 3.1 were written together with the code, so there is no red run from before it. In its place each rule was broken on purpose. The breaks stand below.

The first run of these tests against the server still found these:

- A task with a scope or an input below `sys/` is refused. So the key of a mandate that should be different stands in the words of its task.
- An agent hands in a mandate with `factkeep mandate suggest`, not with its task. So the sentence is found by what that agent worked on. If two sentences can be meant, the page shows none.
- **The button for the yes did nothing.** The server refuses a yes from a browser that does not say what was on the screen. A walk that goes to the end found it. The answer for one mandate has `shown` now.

### Breaks on purpose

| Break | What failed |
| --- | --- |
| A check without words is left out | `a_check_of_tomorrow_is_not_left_out`: 1 check in place of 2 |
| What the person saw is not compared | `one_changed_since_they_looked`, over both stores |
| The map tells the whole mandate | `the_map_names_mandates_without_limits` |
| Each change that was picked counts as looked at | Nothing at first, because the test only asked for "at least". It has exact numbers now, and `a_mandate_is_told_whole` fails with 2 in place of 1 |

`a_mandate_is_told_whole` also has a policy that nobody approved, and it is not named. The walk of the sentence asks that a refused change stands before the button for the yes.

### The page of one policy, from 1.6

```text
$ pnpm test app/page/holding.test.tsx app/page/above.test.tsx
Error: Cannot find module './holding.tsx' imported from web/app/page/holding.test.tsx
AssertionError: look again: expected 'Changed since Ana approved it, 1 Dec:…' to contain 'Until a person says yes, the version …'
Test Files  2 failed (2)
```

## Green

### The page of one policy, from 1.6

```text
$ pnpm types && pnpm test
Test Files  79 passed (79)
     Tests  480 passed (480)
```

### Core and team, from 1.2

```text
$ cargo test -p factkeep-core
test result: ok. 284 passed; 0 failed
$ cargo test -p factkeep-team --test fixed
test result: ok. 6 passed; 0 failed; 3 ignored
```

All 25 test files of the team passed. The ignored ones run over a vault, and were not run.

A rule without words does not compile, because the words come from a match without a default. One with empty words fails `each_rule_has_words_of_its_own`, which names it.

### Server and page, from 1.1, 1.3 and 1.4

```text
$ cargo test -p factkeep --test server -- trust:: actions:: shapes:: map::
trust: 8 passed, actions: 27 passed, map: 8 passed
$ pnpm test
Test Files  36 passed (36)
Tests  191 passed (191)
```

Each action that needs a person names its rule: `each_action_that_needs_a_person_names_its_rule`.

Under a high load a list sometimes answered `behind`, which asks to try again. The same tests passed alone.

A look in a browser, with invented pages: what waits, the three views, all rules, and the width of a phone.

### More pages, Filter, Sort and New, and the measures of the drawing

```text
$ cargo test -p factkeep --test server -- trust:: shapes::
trust: 9 passed
$ pnpm test
Test Files  37 passed (37)
Tests  196 passed (196)
$ cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1 --nocapture
walk::trust::policies_are_narrowed_sorted_and_begun ... ok
test result: FAILED. 93 passed; 3 failed
```

The three that failed, run alone on the same build, twice. Other work kept the computer busy during the long run.

- `five_thousand_pages_are_there_within_a_second`: passed twice, with 48 and 206 ms instead of 1810.
- `the_way_back_leads_to_the_same_place`: passed twice.
- `a_view_is_changed_for_oneself_and_then_for_everybody`: passed once and failed once. It looks at "Only you see this view" while the view is still being saved. This change does not touch that, and the walk is not mended here.

Three walks name what stands at the side, and have "Policies" there now.

Measured in a browser: 700 wide, 36 percent for the name, 35.6 for a row that waits, 20 above the views, 18 above a heading, and nothing runs over at 375.

### Everything, on `9441334`

```text
$ cargo xtask verify
== format == lint == checks == app types == app types of the views == app tests == app == tests == specs
2776 passed; 0 failed; 469 ignored
Totals: 40 passed, 0 failed (40 items)
verify passed
```

Three runs before that failed, each in tests that broke under load and not in this page: one was stopped after a test of the index failed that has passed since, one met lists that were behind (`8b55627`), and one met a race in a test of the index (`9441334`).

### Parts 2 and 3

```text
$ cargo test -p factkeep-team --lib --test control
10 passed; 0 failed
30 passed; 0 failed; 15 ignored
$ cargo test -p factkeep --test server -- mandates::
14 passed; 0 failed; 9 ignored
$ pnpm test
Tests  217 passed (217)
```

The walks are in `crates/cli/tests/server/walk/mandates.rs`: pause all and let one go on, take back in two steps with a change in between, the way of a price, a sentence until the yes, and each word on a wide screen and a phone, in light and dark, also with letters of twice the size.

Under a high load `the_shapes_that_the_browser_knows_are_those_of_real_answers` failed once in its part `news`: the event `changed` was missing, and the mark still stood at 0. The server waits at most 2 seconds for its index and then answers without the news, which come with the next question. The test asked once and took no later news. With the news held back by half a second it failed in the same way, and with `wait`, as a listener asks, it passed. So the test waits now, and the server is as it was.

Everything runs with the join of the main line, and its output stands there. On this branch alone `cargo xtask verify` did not run to its end.

## Not run

- `the_map_leaves_out_what_another_mandate_holds` and the two tests in `crates/server/src/map.rs`. They compile. The lead runs the first one red, without the new lines, and all of them green, with the next join.
- The walk `walk::trust::a_policy_says_which_version_holds`. It compiles, and nobody has run it: the lead runs the server and the walks with the next join. `wayTo` was in the new page already, so this walk was never red for the way back.
- The whole suite and the other walks after the last measures of the page. Only styles changed. The 9 tests of `/v1/trust`, the 19 walks of the page and the frame, and the 196 tests of the web passed on them.
- The wall, 1.5: it waits for 5.5 of `keep-one-tree`.
- The walls of this part, 2.7: a mandate for a closed space, and who sees a mandate sees all of it. They wait like 1.5.
- The trial with a real agent, 3.3. Programs stood in for the agent.
- A look by a person, 5.1. Pictures of each screen were laid beside the drawing.

## With the join of the main line, 28 December 2026

`cargo xtask verify` on a1fc79a9: 3,069 passed, 0 failed, 572 ignored, "verify passed".

All walks on a release build of the same commit: 108 passed, 1 failed. The one is `the_page_goes_on_after_the_server_was_away`: the page had the new content, and the bar still said that the server does not answer. It passed six times alone. This change does not touch that code. The bar waits for the next try of the news, also when another answer has come already, and that is mended apart from this change.

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.
