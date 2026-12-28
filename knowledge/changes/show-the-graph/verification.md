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

## Not run

- The page, which is not there yet, and `cargo xtask verify`.
- The graph of a server over a vault.
