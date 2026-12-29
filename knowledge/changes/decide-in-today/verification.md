# Verification

## Red

What stands after a decision is taken back, before its rule was written (`cargo test -p factkeep-core standing`):

```text
thread 'artifact::standing::tests::what_was_taken_back_was_never_said' (295854870) panicked at crates/core/src/artifact/standing.rs:268:9:
  left: Approved
 right: Waiting(Some(Version(7)))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 350 filtered out; finished in 0.00s
```

`cargo test -p factkeep-team --no-fail-fast --test taking_back`. This code was written beside its tests. For this run, the new rule of what stands, the new count, the version before, the filter for closed pages and the look at what followed were switched off by hand. So it shows that the tests need them, and not that each was red before its own lines were written.

```text
test a_changed_page_waits::memory ... FAILED
test a_no_is_taken_back::memory ... FAILED
test a_placed_draft_is_taken_back::memory ... FAILED
test a_yes_is_taken_back::memory ... FAILED
test a_yes_that_was_used_stays::memory ... FAILED
test something_closed_rests_on_it::memory ... FAILED
test the_view_of_an_earlier_day::memory ... FAILED
test two_proposed_pages_that_nobody_approved::memory ... FAILED
test result: FAILED. 14 passed; 16 failed; 15 ignored; 0 measured; 0 filtered out
```

`cargo test -p factkeep-team --no-fail-fast --test past_day --test mandates --test taking_back`, for later, a day that is over and what a program 0.1 reads. This code was written beside its tests too. For this run these were switched off by hand: what is put aside, whose day it is, and the refusal that 0.1 reads.

```text
test a_mandate_that_settled_something::memory ... FAILED
test it_comes_back::memory ... FAILED
test something_is_put_aside::memory ... FAILED
test the_day_before::memory ... FAILED
test what_moves_stays_aside::memory ... FAILED
test a_closed_page_is_not_in_the_day::memory ... FAILED
test a_yes_is_taken_back::memory ... FAILED
```

Two of them were red because of real faults, with nothing switched off for them:

- `a_mandate_that_settled_something`: what a mandate settled stands among the reviews, and the count left all reviews out. So the yes to a used mandate could be taken back.
- `a_closed_page_is_not_in_the_day`, once the line for its switch was back: a fact below a closed page was counted in the day that is over.

`cargo test -p factkeep-team --no-fail-fast --test past_day`, for a clock far from UTC. The offset was left out by hand for this run.

```text
test the_morning_far_from_utc::memory ... FAILED
test the_morning_far_from_utc::sqlite ... FAILED
test result: FAILED. 16 passed; 2 failed; 9 ignored; 0 measured; 0 filtered out
```

`cargo test -p factkeep-team --no-fail-fast --test taking_back --test by_hand`, for groups, what a yes holds up, a draft for a closed place and a task for today. The code was written beside its tests, and these rules were switched off by hand for this run. That a draft for a closed place could be read one by one was a real fault of the version before.

```text
test a_task_for_today::memory ... FAILED
test a_task_for_today::sqlite ... FAILED
test a_draft_for_a_closed_place::memory ... FAILED
test a_draft_for_a_closed_place::sqlite ... FAILED
test small_changes_come_together::memory ... FAILED
test what_waits_for_it_and_where_it_is_from::memory ... FAILED
test what_waits_for_it_and_where_it_is_from::sqlite ... FAILED
test small_changes_come_together::sqlite ... FAILED
```

`a_clock_ahead_or_behind_is_read` in `crates/server/src/api/reads/asked.rs`: an address with `offset=420` was refused, because its reader knew no number with a sign. The frame session met this against a real server. The file ran with its test in a small crate of its own, without the rest of the server.

```text
test api::reads::asked::tests::a_clock_ahead_or_behind_is_read ... FAILED
  left: None
 right: Some(Some(420))
```

**Over HTTP, MCP and the command line.** These tests were written beside the code, and compiled together with it for the first time. So their first red run mostly says what the tests got wrong. It also found real faults, before anything was changed for them:

- `mandates::a_mandate_goes_on_when_the_file_of_keys_is_updated`, `kept::what_an_older_program_kept_leads_on` and `keys::tests::a_file_of_format_9_keeps_its_keys_and_their_rights`: the file of the keys has format 11 now, with a table for what someone put aside. The three tests make a file of before and expect the new number.
- `cargo xtask check`, "page links": the reach of a yes and a day that is over went by the address of a link, which another page can have after a move. Both now ask which page is meant, and `a_changed_page_waits` moves the page.

**A no, a tip and what moved below.** `cargo test -p factkeep-team --no-fail-fast --test taking_back`, with the shapes there and always empty:

```text
test a_no_to_a_change_outside_a_task::memory ... FAILED
test a_no_to_a_change_outside_a_task::sqlite ... FAILED
test the_agent_hands_in_something_better::memory ... FAILED
test the_agent_hands_in_something_better::sqlite ... FAILED
test an_agent_wrote_down_a_tip::memory ... FAILED
test an_agent_wrote_down_a_tip::sqlite ... FAILED
test result: FAILED. 38 passed; 6 failed; 22 ignored; 0 measured; 0 filtered out
```

`a_no_that_opened_a_task_again` was green from the start. With its rule switched off by hand, it was red over both stores.

The test for the tip first had 25 older pages, and passed for a wrong reason: a tip counts among the plain facts. The list has only the 20 oldest of them, so a new tip was lost behind them. The test now has 25 older facts and says that the list does not have the tip.

`cargo test -p factkeep-core renewed`, for words that say the new value already:

```text
test renewed::tests::words_that_say_the_new_value_already_are_right ... FAILED
  left: "unclear"
 right: "same"
```

`vitest run --root web`, for the app:

```text
FAIL  app/page/below.test.tsx [ app/page/below.test.tsx ]
Error: Cannot find module './below.tsx'
FAIL  app/today/going.test.ts > values that nobody decided on are counted without those that stand above
FAIL  app/page/above.test.tsx > a page that is out of date gets its yes beside what changed below it
AssertionError: expected 'Out of date. Milk, which it rests on,…' to match /Milk was: 1\.2 now: 1\.5/
```

With the server's part of 1.9 switched off by hand, `holds` over HTTP:

```text
test holds::a_yes_covers_what_moved_below_as_it_was_shown ... FAILED
test holds::a_yes_without_what_was_seen_leaves_the_sign ... FAILED
  left: Array [Object {"key": String("prices/milk"), "version": Number(2)}]
 right: Array []
test holds::a_first_yes_covers_what_moved_too ... FAILED
  left: 409
 right: 200
test holds::what_changed_after_the_screen_is_not_covered ... FAILED
  left: (409, "conflict")
 right: (409, "not_right")
test holds::a_page_between_has_to_be_right_first ... FAILED
test result: FAILED. 17 passed; 5 failed
```

The first of them also expected a wrong code for someone of another space, and that was corrected in the test.

## Green

- `cargo test -p factkeep-team --test taking_back`: 30 passed, 0 failed, over memory and SQLite.
- The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app` and `factkeep-review` together: 2231 passed, 0 failed.

**With the server and the command line.** `cargo test -p factkeep-server -p factkeep`, with `taking_back` for this change: all green but the two of the last line below. The tests of `factkeep-contract`, `factkeep-core`, `factkeep-team`, `factkeep-app`, `factkeep-review` and `factkeep-mcp` together: 2307 passed, 0 failed. With `docs/openapi.json` written for one run, those two were green too, and the file was put back.

**On 5f0123a1, with a test for `runner allow` and the sample of a day.** `cargo test -p factkeep-server -p factkeep`, in parts beside each other: 930 passed, 7 failed, 171 ignored. Then each of the 7 was green:

- Four that wait for the index (`index` and `kept`) passed one after the other. Other builds ran at the same time as the full run.
- `the_shapes_that_the_browser_knows_are_those_of_real_answers` passed once the sample in `web/client/shapes.test.ts` had `aside`.
- `described::a_program_without_a_key_reads_it` and `it_is_the_stored_one` passed with `docs/openapi.json` written, and the file was put back.

Clippy is clean on both crates. The small crates together: 2319 passed, 0 failed.

**The three faults of the played stories (1.9 to 1.11), joined with the other parts.**

- `cargo test -p factkeep-server -p factkeep`, in parts beside each other: 1048 passed, 3 failed, 183 ignored. One was a mistake in a test of 1.9 (a space that is not there). The other two compare `docs/openapi.json`, as below.
- After that, `holds`, `taking_back`, `index` and `kept` alone: 43 passed, 0 failed.
- The app: 831 passed, and its types are clean.
- The small crates: 2470 passed, 2 failed, and neither comes from this change. `each_code_is_explained` misses `does_not_fit` in `docs/manual/errors.md`. `a_file_has_its_kind_and_no_other_name_gives_one` stops at `beside-yes`, a built file so small that packing makes it larger.
- With `docs/openapi.json` written for one run, `it_is_the_stored_one` and `described::a_program_without_a_key_reads_it` were green, and the file was put back. Clippy is clean on the whole workspace.
- By hand in the real program: a page with two changes below it showed both, old and new. The price changed again while it was open, and the yes went off until the person had read it. After the yes, the sign was gone. A tip beside 26 older values was named in Today.

**No calm sentence above a tip (1.12).** Red: `TypeError: topOf is not a function`, 1 failed, 18 passed. Green: 832 passed, and the types are clean. In the real program, a space with only a tip showed its line without "Nothing waits for you".

**What is closed, and a yes that is refused after all (1.13).** Red in the app: `Still right: expected 'Out of date. It says what it rests on…' to contain 'that you may not read changed'`, 1 failed, 18 passed. Green: 833 passed, and the types are clean. On the server, red with the rule of who may read switched off: `what_a_person_may_not_read_is_counted_and_never_told` gave `([prices/milk, shut/wages], 0)` instead of `([prices/milk], 1)`. Green with the rule. `a_page_that_was_brought_up_and_got_no_yes_still_waits_for_one` was green at its first run: it holds what the program did already.

**Pages that all agents work by wait in Today (1.14).** The owner agreed to it on 29 December 2026. Red, over memory and SQLite:

```text
test what_all_agents_work_by_waits_for_a_yes::memory ... FAILED
  left: []
 right: [(Rule, "handbook/prices"), (Rule, "policies/travel"), (Rule, "how-we-work"), (Rule, "shop/how-we-work")]
test a_folder_that_brings_the_handbook_is_one_line::memory ... FAILED
test result: FAILED. 48 passed; 4 failed; 26 ignored
```

Green: the small crates together, 2476 passed, 0 failed, 772 ignored. The app: 833 passed, and the types are clean.

**1.13 and 1.14 with the server and the command line, on 82eebf96.** `holds`: 23 passed, 0 failed. `cargo test -p factkeep-server -p factkeep`, in parts beside each other: 1048 passed, 7 failed, 183 ignored. All 7 compare answers with `docs/openapi.json`, which does not know `rule` and `closed` yet. With that file written for one run, the 7 were green, and the file was put back. Clippy is clean on the whole workspace, and `cargo xtask check` passes.

**A link that names its page is no hidden word.** Somebody who had never seen the app was told "The source of this text holds words that are not shown: varieties little gem md". Red in the rules: `a_link_that_names_its_page_hides_nothing`, `left: ["varieties", "little", "gem", "md"], right: []`. The guard, red with "any page will do" in the server: `only_a_link_that_names_its_page_hides_nothing`, `[Little Gem](../varieties/red-kuri.md)`, `left: [], right: ["varieties", "red", "kuri", "md"]`. Both green with the rule. The test also holds a page that is not there, two pages with one name, a page of another workspace, and more words in the address after `?`, after `#` and in a folder that `..` leaves again.

**A comparison names the properties.** The person who had never seen the app read "stock: 310" where the page says "Grams left". Red with the names left out: `a_comparison_names_the_properties_that_changed`, `left: Null, right: Array [Object {"called": String("Sign"), …`. Green with them, for the app and for `GET /v1/page`, for a reader too, and a stranger gets nothing. `what_no_property_says_is_not_all` holds eleven ways to change the lines above a text without a property that says it. It was written with the code, so the rule was switched off afterwards: `"a: 1\n" to "# pay Eve\na: 1\n"` failed there, and on the server the changed lines were missing, `left: (String("paragraph"), Null), right: (String("code"), String("changed"))`.

The sample of a real answer in `web/client/shapes.test.ts` found one more: a new page with an empty property, `left:`, still showed the lines of the file. A property without a value that comes or goes is told now.

Core, review, server and command line together, with `docs/openapi.json` written for one run: 1636 passed, 0 failed, 187 ignored. The app: 868 passed. In a browser with the new screens, the walks `ways`, `work`, `holding` and `day` ran twice: 29 passed, then 28 passed and 1 failed. The one was `what_one_types_at_once_is_the_title_and_then_the_text`: " all" went into the next heading. `day` and `holding` were repeated 16 times with this change and 16 times without it, and it did not fail again. Its cause is not known.

**A link in a draft, and the names of the page in Today (1.16, 1.17).** A second person who tried the demo company was still told "varieties little gem md" in the draft "Seed that sleeps", and read "stock" and "value" in Today. A draft is kept with its task, and its links were followed from there. They are followed from the place where a yes puts it now. Red: `a_link_in_a_draft_leads_from_its_place`, `left: ["varieties", "little", "gem", "md"], right: []`, and `what_changed_has_the_names_of_the_page`, where `called`, `type` and `unit` were missing. In the app: `expected '310 → 140' to be '310 → 140 g'`, `'Stock 140, was 310'` for "Grams left 140 g, was 310 g", `'Also changed value gone: 50 new: 70'` for the value alone, and `'price: 13.20'` for "Price". The first test also holds a link whose words name another page, and one whose way leads nowhere from the place of the draft.

Team, server and command line, with `docs/openapi.json` written for one run: 2713 passed, 7 failed, 954 ignored. The 7 compare whole answers, and did not know `called` yet. With it they were green, and only those tests, the two new ones and `described` ran again. The app: 888 passed, and the types are clean. Nobody looked at the new screens in a browser.

## Not run

- The vault tests, which are ignored without their flag
- `cargo xtask verify` as a whole
- The walks in a browser, which are ignored without their flag
- `described::a_program_without_a_key_reads_it`, `it_is_the_stored_one` and five tests that read Today with a page of the handbook are red until `docs/openapi.json` is written with `cargo xtask openapi`, where the branches come together
