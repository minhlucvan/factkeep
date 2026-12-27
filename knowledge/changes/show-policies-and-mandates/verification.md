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

## Green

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

## Not run

- The whole suite and the other walks after the last measures of the page. Only styles changed. The 9 tests of `/v1/trust`, the 19 walks of the page and the frame, and the 196 tests of the web passed on them.
- The wall, 1.5: it waits for 5.5 of `keep-one-tree`.
