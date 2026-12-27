# Verification

Each task adds its own `###` below these headings. This file is about parts 1 and 2.

## Red

### 1.1 The shapes

`cargo test -p factkeep-contract`: 2 of the 4 new tests failed.

### 1.2 and 1.3 The rules in the core

`cargo test -p factkeep-core --lib mandates`, with the shapes in place and each rule only giving nothing:

```text
test result: FAILED. 5 passed; 11 failed; 0 ignored; 0 measured; 239 filtered out
```

`cargo test -p factkeep-core --lib review`:

```text
test review::tests::what_a_mandate_accepted_is_not_waiting ... FAILED
test result: FAILED. 11 passed; 1 failed; 0 ignored; 0 measured; 244 filtered out
```

### 1.2 and 1.4 The commit of the team

`cargo test -p factkeep-team --test mandates`, each test in memory and in SQLite, and over a vault if asked for:

```text
mandates: test result: FAILED. 4 passed; 30 failed; 17 ignored; 0 measured; 0 filtered out
```

### Rules that came later, each taken out once

These rules came without a red run, because no build could run that night. So on the new base each was taken out by a switch that was in the code for this run only, and the tests of `mandates`, `review` and `power` in the core and of `mandates`, `control` and `playbooks` in the team ran. Without a break all passed: 36, 48, 22 and 110.

| Taken out | What failed |
| --- | --- |
| What gives power needs a person, always | `no_ruling_counts_where_agents_work_by_it`, `what_gives_power_is_covered_by_nothing`, `what_a_mandate_accepted_is_not_waiting`, `an_accepted_page_comes_to_power`, `what_gives_power_waits`, `what_moved_to_power_comes_back_without_a_ruling` |
| The sentence says that quotes are not compared and that small steps can add up | `one_sentence_says_what_counts_without_a_look` |
| A limit also counts from the last value that was settled without it | `small_steps_do_not_add_up`, `small_steps_add_up` |
| `agrees-with` says that nobody approved the other value | `a_value_that_nobody_approved_is_named` |
| What a task asks a person about, or what comes before a yes, waits | `what_a_task_asks_a_person_waits`, `what_comes_before_a_yes_waits`, `no_mandate_says_yes_for_a_person` |
| Each mandate that left a change is stored and counted | `all_that_left_a_change_are_named`, `who_accepts_leaves_nothing` |
| An older version knows its address when the next came | `what_moved_comes_back_as_it_was`, `what_moved_to_power_comes_back_without_a_ruling` |
| Only the ledger writes what a mandate said | Nothing, at first. Only the server's tests looked at it, and there another gate stands before this one. So the team got `nobody_else_writes_a_ruling`. It failed without the rule, over each store. |
### 2.2 An undo after a move

`cargo test -p factkeep-team --test control` on the new base, before the repair: 18 passed and 4 failed, `what_moved_comes_back_as_it_was` and `what_moved_to_power_comes_back_without_a_ruling` over each store. After any move of a page, an undo wrote that the value is wrong and did not bring back the one before.

### 2.6 Every mandate that left a change

`cargo test -p factkeep-team --test mandates`: 44 passed and 4 failed.

```text
all_that_left_a_change_are_named:  left: [five]     right: [five, four]
who_accepts_leaves_nothing:        left: (Day, 0)   right: (Day, 1)
```

### Saving without a mandate

`cargo test -p factkeep-team --test hardened`: `a_write_without_a_mandate_reads_no_news` failed with 4 instead of 0. Every save took in the news of the whole space first, also where nobody ever gave a mandate. A page has to be saved however far the lists are. The full run of the server showed the way to it: "hardly anything was saved".

### From the review of the lead, after the full verify

- **A decision at the same moment.** `a_decision_and_a_mandate_never_cross` lets a person decide before each call to the store in turn. It failed: a refusal between reading and committing was passed over, and the mandate accepted the value all the same. The commit now expects the decision that was read. With that alone it still failed for the fact that `agrees-with` compares with, so that decision is expected too. What changes further away at that moment is in `docs/limits.md`.
- **Many agents who try a mandate.** `a_mandate_that_agents_try_stands_in_the_line_of_searches` failed with "it passed all that stood in the line". A try reads the history of every fact, so that of a program now waits in the line of its space, as `check` and `explain` over MCP do.
- **How long one try takes:** over 5,000 facts with one version each, 366 days and two rules, over HTTP: 0.34, 0.24 and 0.38 seconds in a build without optimisation.

## Green

On the base e726e20. The tests of the team over a vault are left out, as in the gate: they are run by hand.

- Contract, core and app: 553 tests. Team: 867, with the kill and the moments in between.
- The command line, the documents and MCP: 46, 15 and 52.
- After the repairs from the review: the whole team, 868 tests, and the server's tests for searches and mandates, 20.
- The walks in a real browser, before the join: 8 for mandates and Today. All of them after the join: see below.
- In the two full runs of the server's tests before that, a few tests got "the lists of this space are being prepared" on a busy computer, each time others. Alone they passed, and in the run below too.

`cargo xtask verify` on the commit "Say it as the lint wants it", on 28 December 2026:

```text
== format
== lint
== checks        (14 checks, all ok)
== app types
== app types of the views
== app tests
== app
== tests         2860 passed, 0 failed, 505 ignored
== specs         Totals: 42 passed, 0 failed (42 items)
verify passed
```

Most of the ignored ones run over a vault or need a browser.

**After the join with 91aa062** (walls, suggestions, the page of policies), on the commit "Let a test of the line of searches end when the index is behind":

```text
== tests         2989 passed, 0 failed, 545 ignored
== specs         Totals: 45 passed, 0 failed (45 items)
verify passed
```

All walks in a real browser, in a release build: 99 passed, 0 failed.

The run before that one never ended. `a_mandate_that_agents_try_stands_in_the_line_of_searches` holds the index behind on purpose, and since the join the client of the tests asks again until it is not behind. The test asks once now, and gives up after a while.

## Added to the plan

The scenario "A step asks for a yes" came from the session that leads the release, and was not in the plan that the owner accepted. The requirement now also names the skills, tools and places of an agent, the rules of a collection, and suggested words. All of these follow from "what gives power needs a person". The first four are closed by rules that were there before. **Suggested words** came with the join: `no_mandate_accepts_a_suggestion`, and `what_an_agent_makes_while_it_tries_words`, which also holds that an acceptance does not count as a person having read a result. Nothing below `sys/` is ever covered, and the rest is asked of `has_power` alone, so a mandate has no list of its own.

The same session asked for more, also not in the accepted plan: "The yes comes later in the work", "What a yes would mean", and the requirements "A mandate works behind one wall" and "What a mandate did is as closed as its pages" with their fifteen scenarios.

## Decided by the lead

**Two mandates left the same change** (task 2.6). The lead decided this for the owner on 28 December 2026. It is built, except what a reader behind the wall may not see: that waits with the fifteen scenarios below, because nothing can be closed yet.

- The stored answer gets an optional list of the other mandates, each with its version and its reason. An old answer without it reads as before.
- The list is there only if the change was left to a person. If a check of one mandate says no, that holds the change also where another would accept it, as today. The one that would accept it left nothing to anybody, so it is not in the list.
- Each mandate counts by its own reason, as `counted` does now: a check in `stopped`, a full day in `over`, and a person, a pause or the end in neither.
- Whoever may not read something that an entry names does not get this entry. They get the rest, and nothing says that one was left out. No stored reason names anything closed.
- Tests: two that both stop it; one that accepts and one without room; an old answer without the list; a reader who may not see one of the two.

**For the page, not built,** as task 2.4 of `show-policies-and-mandates`: `mandate.undo` takes the commit that the person saw, and there is a read of all that one mandate left to a person.

## Open

- **2.5, Today:** the design of the app has no mandates, so the owner was asked how it should look. On 28 December 2026 they said yes to this order: what a mandate left to a person, one line for each mandate that opens all it accepted, and a sample to look at. It is built. The tests and a walk in a real browser pass, with "A normal day" and "A look afterwards". The walk also opens the list of all pages and the page of a decision with an accepted page in them. It found that the opened list of a mandate had links that were too low to press, and that is repaired.
- **The wall for reading:** the fifteen scenarios of "A mandate works behind one wall" and "What a mandate did is as closed as its pages" wait for `Walls`, `Sight` and `View` of the change `keep-one-tree`. No rule of our own says who sees what.
- **What reading the code showed on 28 December:** `mandate try` tells closed keys, counts and values to everybody who may read, without any approved mandate. Leaving out `agrees-with` does not change that. Counts, the limit for a day, `undo` and stored reasons tell something too.
- **The order, as the lead decided it on 28 December:** mandates may join before the wall, because nobody can close a page yet. In return the first commit that lets anybody write `sys/access` comes only when the fifteen are green. `nothing_can_be_closed_while_no_mandate_asks_for_it` holds this, and goes away with the wall part. To leave out only `agrees-with` is no way out, because `mandate try` and the counts would still tell.
- **A result that waits for a signature** must never be covered. Its type is not in this base, so the test waits for the branch that brings it.
- **Parts 3 and 4:** "A script is not there", "The change moves on during its check", "Another agent judges", "The author is the judge", "The change talks to the judge", "Twenty of twenty", and the judge in "Someone asks why".
- **Sources:** nothing can write below `sys/sources/` yet. The tests use an agent instead. The change `add-sources` must let only its runner hand in what a source brought.
- **Without a server,** `add`, `set`, `apply` and the tool `write` do not go through the team. What a mandate covers waits for a person there.
- **Agents read the limits:** by reading the code, on each way in. `an_agent_can_read_the_limits` says so.
- **A large space with a mandate:** there a save that waits for a yes takes in all news first, so it waits while the lists are prepared for the first time. Without a mandate it does not.
- **`mandate try`** counts a past change also if a task had asked a person about it.
