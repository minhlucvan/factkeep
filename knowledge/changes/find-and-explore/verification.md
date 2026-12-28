# Verification

Each task adds its own `###` below these headings.

## Red

### Passages and trust, from 2.2

The tests ran against functions that gave nothing.

```text
$ cargo test -p factkeep-core -- found:: passages::
test result: FAILED. 0 passed; 13 failed
```

### Rules that hold, from 3.1

```text
$ cargo test -p factkeep-core --lib -- holds::
test result: FAILED. 0 passed; 6 failed
```

### Map, from 3.2

```text
$ cargo test -p factkeep --test server -- map::
{"code":"not_found","message":"there is no such route: see docs/server.md"}
test result: FAILED. 0 passed; 4 failed
```

The whole server suite then failed in two places. The list of tools had 10,103 characters, and its limit is 10,000. The limit stayed, and words were cut from the descriptions. And the test of wrong names tries each tool, so it needed one for `map`.

### Rules with a claim, from 3.3

```text
$ cargo test -p factkeep --test server -- map::
map::a_claim_names_the_rules_that_hold: called `Option::unwrap()` on a `None` value
test result: FAILED. 4 passed; 1 failed
```

### The bench, from 1.5

Two checks failed on the first run, and both mistakes were in the bench: one read a name that `check` does not give, and one call did not fit its own function. No mark was changed.

### Policies are rules, from 3.1

```text
$ cargo test -p factkeep-core --lib -- power:: holds::
holds::tests::the_handbook_and_the_pages_above_a_place_are_its_rules ... FAILED
power::tests::the_places_that_agents_work_by ... FAILED
test result: FAILED. 6 passed; 2 failed
```

### A rule vanished from the map, from 3.2

Seen while the page for policies was made. The index forgets the yes to an earlier version when a person refuses the newest.

```text
$ cargo test -p factkeep --test server -- map::
a_rule_still_holds_after_a_change_to_it_was_refused
  left: []
 right: ["policies/travel"]
a_rule_in_the_trash_holds_until_a_person_says_yes
  left: []
 right: ["policies/travel"]
a_rule_has_the_title_that_a_person_approved
  left: "Travel as you like"
 right: "policies/travel"
```

## Green

### What a company expects, from 1.5

```text
$ python3 evals/enterprise/bench.py PATH      (the build before, cc1d3e9)
13 ok, 0 FAIL, 2 NOT BUILT
$ python3 evals/enterprise/bench.py PATH      (this build)
14 ok, 0 FAIL, 1 NOT BUILT
$ python3 evals/enterprise/selftest.py PATH
each of 27 faults was seen
SELFTEST OK
```

Not built is the state, the reasons and the source on each hit, which is part 2.

### Map and rules, from 3.1 to 3.3

```text
$ cargo test -p factkeep --test server -- map::
test result: ok. 5 passed; 0 failed
```

On the test company, the map of the whole space names the page that answers 12 of 17 questions about which rule holds. Before `policies` counted, it was 2. This was seen before the final form of the order was chosen, so it is no blind result.

### An approved rule holds until a person ends it, from 3.2

```text
$ cargo test -p factkeep --test server -- map::
test result: ok. 8 passed; 0 failed
```

The index itself is as it was. So lists show no yes for a page whose newest version was refused, and the map does not count that page as approved.

## Not run

- **No full `cargo xtask verify` has passed yet.** Format, lint, the checks and the app passed. The last complete run of the server suite had 501 passed and 7 failed. Two were the words of the tools, mended since. Five passed when run alone, on a computer that was busy with other builds. The run after that was stopped, because less than 3 GB of the disk were free.
  - `after_a_move::a_page_that_moved_stands_in_each_list_once`: the lists were still being prepared (503).
  - `index::without_room_for_the_index_the_rest_goes_on`: the lists were never ready in time.
  - `index::whoever_is_killed_again_and_again_says_the_same_as_a_new_one`: the output shows no clear reason.
  - `folders::two_programs_watch_one_folder`: waited too long.
  - `news::sleepers_hold_up_neither_others_nor_the_end`: a connection ended early.
  That load is the cause is likely for the first, second and fourth, and not proved for any.
- Part 2.1, 2.3 and 2.4, the new `find`: `save-the-index` 2.8 changes the same files and is not committed yet.
- Part 4, search by meaning: it needs 2.3, a model that somebody has to download, and a sentence in the Vision.
- Real agents over the questions, 1.4: the owner sees the cost first.
- `evals/speed` for this change.

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.

With the old rule put back into `map.rs`, `the_map_leaves_out_what_another_mandate_holds` failed: it still named `mandates/tea-prices/few` and `wide` inside one that was paused.
