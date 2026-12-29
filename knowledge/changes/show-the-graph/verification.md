# Verification

Each task adds its own `###` below these headings.

## Red

### A yes makes nothing stale, from 1.1

There was no red run. The test asks how it is today, and it was green the first time it ran.

### Who decided and which work gave it, from 2.3

The tests ran against a function that gave nothing.

```text
$ cargo test -p factkeep-team --test standing
`plan` is missing
`shop/tea` is missing
test result: FAILED. 0 passed; 14 failed; 7 ignored
```

### A link from how it is written, from 2.2

```text
$ cargo test -p factkeep-core --test links
assertion `left == right` failed: #place
  left: None
test result: FAILED. 7 passed; 1 failed
```

### The server, from 2.1 to 2.4

The route was there and gave nothing.

```text
$ cargo test -p factkeep-server --lib graph::
test result: FAILED. 0 passed; 2 failed
$ cargo test -p factkeep --test server graph::
`plan` is missing: {"complete":true,"lines":[],"things":[],"total":0,"upto":3}
test result: FAILED. 0 passed; 10 failed
```

`a_value_reaches_a_plan` failed there for a wrong reason: its claim came from another program than its push. That was put right, and with a limit of 0 things it fails because nothing is there.

Two tests came later, and each failed first:

- `a_wrong_value_is_not_there` found a mistake. A person who wrote only a value that is left out stayed in the graph, tied to nothing.
- `a_long_value_is_cut`: values were cut after 80 characters, and not after 2,000 as planned.

### The page, from 3.1

The first tests of the page were red only because its files were not there. These failed first for the right reason:

- 7 tests for the shape of the answer, 1 for the signs of pages, 3 for what a new version did to the pages above it.
- 2 tests for the no: there was no button, and nothing that says when one may stand there.

The test for a long value came with its code and was not seen red.

### The walks, from 3.2

The first run against the real server found three mistakes in the app and three in the walks. In the app:

- After a no, the way led to `/pages/…`, where a value has no page. It leads to `/w/…` now.
- The side of the older pages had no row "Graph".
- The shape in `web/client/shapes.ts` had no `upto`. The real answer is compared with a sample now.

## Broken on purpose

### Who decided and which work gave it, from 2.3

Each line was changed alone, and the named tests of `cargo test -p factkeep-team --test standing` failed.

| Broken | Noticed by |
| --- | --- |
| What a mandate left does not wait | `a_mandate_said_something` |
| Only what a mandate left waits | `the_task_is_named`, `a_yes_from_before_it_came_to_power_does_not_count` |
| A yes to any version counts | four tests |
| A yes from before a move to power counts | `a_yes_from_before_it_came_to_power_does_not_count` |
| A mandate goes before a person | `a_mandate_said_something` |
| The older version that counts is not told | three tests |
| An older yes does not make it wait | `a_newer_version_waits` |
| A mandate that moved has its old address, in both places | `a_mandate_that_moved_is_named_where_it_stands` |
| The task of an older version is named | `the_task_is_named` |
| Refused is told as nobody | three tests |
| Nobody needs a right | `what_nobody_knows_is_left_out` |

One of the two places of a mandate that moved was not noticed at first. The test has a value of its own for it now.

### Out of date through all levels

`stale` goes through `stale_through` now, so both have one rule. With one level only, the tests of `staleness` fail.

### The server, from 2.1 to 2.4

The first three were noticed by the tests in `crates/server/src/graph.rs`, the others by `cargo test -p factkeep --test server graph::`.

| Broken | Noticed by |
| --- | --- |
| The gate lets everything through | `graph::tests` |
| A place that is tied to too much keeps its neighbours | `graph::tests` |
| Above the most, the first ones are given | `graph::tests` |
| Out of date goes through one level only | `a_value_waits_and_then_a_person_says_yes` |
| No line is behind | the same |
| A waiting value counts, a refused one counts, or a refused one waits | the same |
| There are lines between things elsewhere | `a_place_comes_with_what_it_is_tied_to` |
| A link forgets on which page it stands | four tests |
| A wrong value stays, or who came only with it | `a_wrong_value_is_not_there` |
| Who approved is not told | four tests |
| The task is not told | `a_value_reaches_a_plan` |
| No icon | `a_page_has_its_sign` |

Three changes were not noticed:

- A mandate that approved is taken for a person. Its page is in the graph already, so the answer is the same.
- The question to the index does not leave out what is below `sys`. The index does not take what Factkeep keeps for itself as a value, so this is a second guard.
- A link with several possible pages takes the first one. The two pages with one name in the test are another case, and no line leads to them.

### The graph and the page say the same

The test holds together what was there already, so it was green when it could first read the page. Each of these made `a_thing_stands_in_the_graph_as_on_its_page` fail:

- The short way: a yes to any version counts, a yes from before the move counts, what nobody looked at waits, or what a mandate left does not wait. The last one was noticed only after the test got a page whose first version was left.
- The long way: refused is told as nobody, what a mandate accepted waits, or a newer version after a yes is looked at by nobody.
- The page: it does not say that a mandate accepted it.

## Green

### A yes makes nothing stale, from 1.1

```text
$ cargo test -p factkeep-team --test control a_new_version
test a_new_version_makes_stale_before_any_yes::vault ... ignored
test a_new_version_makes_stale_before_any_yes::memory ... ok
test a_new_version_makes_stale_before_any_yes::sqlite ... ok
test result: ok. 2 passed; 0 failed; 1 ignored
```

### Who decided and which work gave it, from 2.3

```text
$ cargo test -p factkeep-team --test standing
test result: ok. 18 passed; 0 failed; 9 ignored
$ cargo test -p factkeep-team --test standing --test control -- --ignored
test result: ok. 16 passed; 0 failed
test result: ok. 9 passed; 0 failed
$ cargo test -p factkeep-core
test result: ok. 350 passed; 0 failed
```

The ignored ones run over a vault. After that run, one test of `standing` got one more value.

### The server, from 2.1 to 2.5

```text
$ cargo test -p factkeep --test server graph::
test result: ok. 12 passed; 0 failed
$ cargo test -p factkeep --test server
test result: ok. 638 passed; 0 failed; 167 ignored
$ cargo test -p factkeep-server -p factkeep-review -p factkeep-team
0 failed
```

The two larger runs were before the last change, which cuts a value after 2,000 characters. The numbers are in `design.md`. They were taken before that change too, with values that are not cut.

### The graph and the page say the same

```text
$ cargo test -p factkeep --test server graph::
test result: ok. 13 passed; 0 failed
```

### The page and the walks, from 3.1 and 3.2

```text
$ pnpm test
Tests  624 passed (624)
$ cargo test -p factkeep --test server walk:: -- --ignored --test-threads=1
test result: FAILED. 165 passed; 1 failed
$ cargo test -p factkeep --test server walk::frame::the_keyboard -- --ignored --test-threads=1
test result: ok. 2 passed; 0 failed
$ cargo test -p factkeep --test server
test result: FAILED. 638 passed; 1 failed
$ cargo test -p factkeep --test server app::
test result: ok. 25 passed; 0 failed
```

The one walk counted key presses through the side, and the new row adds one. The one test holds the list of addresses of the app, and `/graph` was not in it. Both were put right and ran again alone, not the whole run.

The page is as the design: ten pictures, light, dark, wide and phone, were laid beside it. 500 things come in 0.8 seconds and 2,000 in 3.8 seconds, in a browser without a graphics card.

**Two faults seen while filming, mended on 29 December 2026.** Web tests, red first:

```text
AssertionError: dot: expected [ '../page/page.css', …(1) ] to deeply equal [ '../../design/drawing.css' ]
AssertionError: 375 x 640: expected 0.44416 to be greater than 0.5
```

The dots in the box "Show" were all green as soon as a page had been open, because the styles of a page have a `.dot` too. They have a
name of their own now, and a test holds that name. The first line above is from an earlier form of that test, which read the styles of
all features. `cargo xtask check` refuses that, so it reads only the shared ones now. In a trace the panel takes at most 34 % of the width or 36 % of the
height, and a trace that is wider than the room leaves none of it empty. Looked at in Chrome at 1000, 960 and 375 pixels. The walks of the
graph have not run on this.

## What waits, as in Today

Somebody who saw the app for the first time read "Nothing waits for you" in Today and "Needs a look 2" in the graph. Red before the
change:

```
 Test Files  3 failed | 4 passed (7)
      Tests  3 failed | 66 passed (69)
```

One of the three files could not be loaded, because `waiting.ts` was not there yet. The graph now takes from Today what waits, and
what is out of date has a view of its own. Looked at in Chrome with the invented company of `crates/example/demo`: Today and the
graph both said 6, later 7 and 5, also with things that are not on the map. The first try said 5 beside the 6 of Today, because an
agent whose handbook waits is hidden at first. A test holds that now. The changed walk of the graph has not run.

## Not run

- `cargo xtask verify`.
- The graph of a server over a vault.
