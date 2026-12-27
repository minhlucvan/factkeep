# Verification

The runs are in the order of the tasks.

## Red

**1.1, shapes of the contract.** With the derived shapes alone, `cargo test -p factkeep-contract --test shapes`:

```text
Key: {"Author":{"additionalProperties":false,…
  left: Null
 right: String("^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*$")
Get:
/at/time/ is now "x": it is refused, and the description allows it: {"at":{"time":"x"},"keys":[]}
Member:
/at/ is now "x": it is refused, and the description allows it: {"at":"x","by":"ana","stands":"team"}
test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
```

One of the six, `pages_and_what_people_say_about_them`, failed there for a mistake in its own example, and was then mended.

**1.2, shapes of the team.** With the derived shapes alone, `cargo test -p factkeep-team --test shapes`:

```text
Push:
/next/0/scope: it is read, and the description says: `/next/0/scope` does not fit `anyOf`: [{"$ref":"#/$defs/Key"},{"type":"null"}]
TriggerAsk:
/bundles/sys/bundles/shop/ is now "x": it is refused, and the description allows it: {"bundles":{"sys/bundles/shop":"x"}}
test result: FAILED. 3 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out
```

The first was a scope with a slash at its end, `prices/`, which is read and was not described. The second was a hash.

**The three product changes of `measure-every-step` (2.1 to 2.4), taken in after 1.2.** With the fields alone and no behaviour, `cargo test --no-fail-fast -p factkeep-team --test results --test workspace`:

```text
thread 'a_wrong_name::memory' panicked at crates/team/tests/results.rs:95:56:
Ok(Pushed { written: [Dependency { key: Key("east"), version: Version(1) }, …
thread 'outside_of_the_scope::memory' panicked at crates/team/tests/results.rs:41:51:
Ok([Key("sys/tasks/2026-03-01-548efa50e70b/a")])
test result: FAILED. 8 passed; 12 failed; 10 ignored; 0 measured; 0 filtered out
- `outputs/results/east.md`: one line, `ANSWER: ` and then the number is no line of # Write the weekly report
test result: FAILED. 29 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

`none_is_named`, `someone_else_holds_it` and `a_draft_counts` passed there: the first two say what must stay as it is.

A note lets the task end only if it names the missing key. Over MCP each push has a note, such as "Counted", so any note would have made the check empty.

**1.3, the number of the protocol.** `cargo test -p factkeep --test server protocol::`:

```text
thread 'protocol::a_new_field_disturbs_nobody' panicked at crates/cli/tests/server/protocol.rs:100:5:
error: the answer of http://127.0.0.1:60897 cannot be read: unknown field `new`, expected one of `by`, `instance`, `agent`, `until` at line 1 column 172.
thread 'protocol::each_answer_has_the_number' panicked at crates/cli/tests/server/protocol.rs:54:5:
  left: Object {"ok": Bool(true)}
 right: Object {"ok": Bool(true), "protocol": Number(1)}
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 395 filtered out
```

A server that speaks 2 and 3 does not exist yet, so that part is tested on the function that decides, and the real server with the numbers 0 and 2.

**1.4, the table and the description.** `cargo test -p factkeep --test server described::`, and `cargo test -p factkeep-server --lib api::` before the file was written:

```text
assertion `left == right` failed: HTTP/1.1 401 Unauthorized
{"code":"no_key","message":"this needs a good key: send `Authorization: Bearer` and your key. …
test described::a_program_without_a_key_reads_it ... FAILED
docs/openapi.json does not say what the server does. If this change is meant, write it with `cargo xtask openapi`:
test api::openapi::tests::it_is_the_stored_one ... FAILED
```

**1.5, the checks.** With a route `/v1/team/new` put into `day.rs`, `cargo xtask check`:

```text
FAIL  routes: an address that nobody described gets rules of its own, and other programs cannot find it
  crates/server/src/day.rs:35
    problem: `/v1/team/new` is not described
```

On their first run against all tests of the server, the real answers showed two mistakes, and one answer that no address gives:

```text
PUT /v1/files/f3877e8a… answers what docs/openapi.json does not say: the code "only_sees" is not there for 403
test files::an_address_is_a_hash_and_nothing_else ... FAILED
HTTP/1.1 400 Bad Request
content-type: text/plain; charset=utf-8
GET /v1/me answers what docs/openapi.json does not say: the status 431 is not there
test result: FAILED. 365 passed; 3 failed; 32 ignored; 0 measured; 0 filtered out
```

The code was missing in the table. The answer in plain text came from the library, for an address such as `/v1/files/%ff`, and is now one of ours with a code. The connection itself gives 431, before there is an address.

`breaks` found nothing at first when an address went away, because the test looked for it under a wrong name:

```text
thread 'api::breaks::a_break_is_named' panicked at crates/server/src/api/breaks.rs:315:9:
/paths/~1v1~1me: ""
```

**2.1, the tools from their types.** The list as it was is in `crates/cli/tests/server/tools.json`. Before the change, `wait` of `inbox` was renamed in its type, and nothing showed it:

```text
test tools::each_word_that_agents_read_is_meant ... ok
```

After the change, on the way to the same words, the same test and the limit both failed:

```text
the tools are not what tests/server/tools.json says: [
        "            \"description\": \"Keys it says to give that need no change, each with why\",",
        "            \"additionalProperties\": false,",
thread 'tools::the_tools_are_short' panicked at crates/cli/tests/server/tools.rs:99:9:
10020 characters
test result: FAILED. 367 passed; 2 failed; 33 ignored; 0 measured; 0 filtered out
```

Then the list was the same, byte for byte.

**2.1, afterwards: shorter lists, and `gives`.** `tools.json` changed on purpose: the lists no longer say `additionalProperties: false`, because the refusal says it better, and its room goes to `gives` in `assign`. The lead agreed on 27 December 2026. Before the change:

```text
thread 'tools::an_agent_hears_that_a_task_can_name_its_results' panicked at crates/cli/tests/server/tools.rs:441:5:
  left: Null
 right: "array"
test tools::a_name_that_no_tool_has_is_refused_with_the_nearest ... FAILED
inbox: {"code":"invalid","message":"unknown field `wiat`, expected `wait`"}
```

The second one stopped there because the test looked for the code in a wrong place, but the answer shows that the nearest name was missing.

**1.4, afterwards: a reader sends a file.** `files::a_reader_hears_no_before_anything_is_read` passed at once, and nobody has seen it fail. In the same test, a key that may work gets 400 for the wrong address, and not 403.

**6.1 and 6.2, places for people.** `cargo test -p factkeep --test server people_first::`, with the files of the server as they were before:

```text
thread 'people_first::a_person_does_not_stand_in_the_line_of_agents' panicked at crates/cli/tests/server/people_first.rs:83:5:
32 requests of agents were answered first
thread 'people_first::a_person_does_not_wait_for_their_own_agents' panicked at crates/cli/tests/server/people_first.rs:100:5:
33 requests of their own agents were answered first
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 402 filtered out
```

A first form of this test failed too, before and after the change, because it measured something else: each request of an agent took 7 ms, so all of them were done while the page was saved. Now each one takes a second.

**3.1 Actions.** `cargo test -p factkeep --test server actions::`, before there was any code:

```text
test actions::a_claim_needs_the_name_of_a_program ... FAILED
test actions::a_role_is_looked_at_before_anything_else ... FAILED
test actions::an_action_that_does_not_exist ... FAILED
test actions::a_task_from_its_beginning_to_its_end ... FAILED
test actions::a_run_is_started_skipped_and_stopped ... FAILED
test actions::a_tool_is_asked ... FAILED
assertion `left == right` failed: HTTP/1.1 404 Not Found
```

Two of them had a mistake of their own, mended since. The one about roles asked for an agent with the role `approve`, which no key can have, so it stopped there and never showed its own red. The one about names sent a name.

**3.2 Reads of tasks and people, with the mark.** `cargo test -p factkeep --test server reads::`, before there was any code:

```text
test reads::every_read_has_a_mark_and_refuses_what_it_does_not_know ... FAILED
only 0 reads are described
test reads::the_tasks_are_read ... FAILED
test reads::a_read_that_brings_nothing_new_is_empty ... FAILED
test reads::the_people_and_their_keys_are_read ... FAILED
test reads::a_good_mark_opens_nothing ... FAILED
test reads::the_runs_and_playbooks_are_read ... FAILED
assertion `left == right` failed: HTTP/1.1 404 Not Found
```

**3.2 Reads of pages.** The same command, before there was any code for them:

```text
test reads::what_a_page_was_and_who_made_it_is_read ... FAILED
test reads::names_and_favourites_are_read ... FAILED
test reads::a_page_is_read_and_a_yes_changes_its_mark ... FAILED
test reads::what_waits_and_one_file_are_read ... FAILED
test starting::no_agent_comes_in_before_a_yes ... FAILED
assertion `left == right` failed: HTTP/1.1 404 Not Found
```

The check of the answers did not know lists of a fixed length (`prefixItems`, `minItems`, `maxItems`), and said so. It learned them with a test of its own.

`protocol::a_new_field_disturbs_nobody` failed once with `Connection reset by peer`: its stand-in for a server closed before it had read the whole request. Now it reads all of it.

**3.2, pages by `id`.** The code was written before the test ran, because nothing could be built then. So it was taken out, the test failed, and it was put back:

```text
test reads::a_page_is_found_by_its_identity_and_by_an_older_address ... FAILED
it has no id
```

With the code, the same test found that the description did not say how a commit to an older address is refused: `the code "moved" is not there for 409`. Now it does. The test moves the page in the store while no server runs, because a server lets no move through before 7.1 of `keep-identity`.

**The form of a text.** Measured with the longest page of the example, 249,254 bytes: the answer had 1,463,088, of them 686,271 for the editor, 522,140 in blocks and 253,255 as Markdown.

```text
test reads::a_text_comes_in_the_form_that_was_asked_for ... FAILED
  left: [true, true, true]
 right: [true, false, false]
```

**3.3, lists.** Before the code, each of the eight tests of `lists::` failed, most of them with `404 Not Found` or without `complete`. Each reads a list part by part and changes something before every further part: an entry before what was read, the very entry that `next` names, one behind it. The file of a space was damaged by one byte to see a list that names what nobody can read. Two tests came after the code: more than 100 groups, and the questions.

**`page.seen` and `looks`.** Before the code, `page.seen` answered 404, "there is no such route". The test of the signs first failed only for its own setup, since it looked for a yes where none was needed. So the signs were taken out of the finished code for a moment, and it failed for them: "Leaf in news", nothing instead of the sign.

## Green

Parts 1 and 2, and 6.1 and 6.2, on 27 December 2026, after `add-past-views` (c0e629b) was merged in. `cargo clippy --workspace --all-targets --locked -- -D warnings` said nothing, and all checks of `cargo xtask check` were ok. `cargo test --locked --no-fail-fast -p NAME`, one crate after the other:

```text
factkeep-contract exit 0 51 passed 0 failed 0 ignored
factkeep-core exit 0 194 passed 0 failed 0 ignored
factkeep-conformance exit 0 3 passed 0 failed 0 ignored
factkeep-mcp exit 0 4 passed 0 failed 0 ignored
factkeep-server exit 0 32 passed 0 failed 1 ignored
factkeep-store-remote exit 0 77 passed 0 failed 0 ignored
factkeep-team exit 0 714 passed 0 failed 313 ignored
xtask exit 0 17 passed 0 failed 0 ignored
factkeep exit 0 511 passed 0 failed 33 ignored
```

3.1, and 3.2 without `id`, on 27 December 2026, after `add-past-views` (8251294) was merged in. `cargo clippy --offline --workspace --all-targets -- -D warnings` said nothing, and `cargo xtask check` had no failure. `cargo test --offline --no-fail-fast -p NAME` for each crate that changed:

```text
factkeep-conformance 3 passed 0 failed
factkeep-review 94 passed 0 failed
factkeep-server 32 passed 0 failed
factkeep 530 passed 0 failed
xtask 34 passed 0 failed
```

3.3, on 27 December 2026, with the same commands. In the first run three tests failed: two that compare a whole answer, which now says `complete` and `upto`, and the one that holds the shapes of the browser against real answers, since `changed` names the `id` of a page now. The type and the sample in `web/client` got it too.

```text
factkeep-team 716 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 98 passed 0 failed
factkeep-server 34 passed 0 failed
factkeep 544 passed 0 failed
xtask 39 passed 0 failed
```

The join of 3.3 with `collection.change` (d0174c8), on 27 December 2026. Every test of both sides is kept as it was, and two are new: a described collection part by part, and a view that asks for something that is gone. The same commands:

```text
factkeep-contract 61 passed 0 failed
factkeep-core 195 passed 0 failed
factkeep-team 716 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 98 passed 0 failed
factkeep-server 34 passed 0 failed
factkeep 557 passed 0 failed
xtask 39 passed 0 failed
```

With `page.seen` and `looks` after that: the same numbers, but factkeep 559 passed 0 failed. The walks were not run again.

The walks in a real browser, with the released build: `a_collection_of_five_thousand_pages_is_quick` and `a_person_works_in_a_collection` passed, and so did all other walks through the app of today. 11 tests of the new parts and of the trial of an editor failed at once with "is not built", because the tools of `web` are not installed here.

3.5, on 27 December 2026. First the tests, without the actions. All 15 failed because there was no such address:

```text
test page_actions::a_page_is_saved_in_four_ways_with_one_result ... FAILED
test page_actions::a_page_is_approved_refused_and_spoken_about ... FAILED
test page_actions::a_draft_is_put_in_its_place ... FAILED
...
test result: FAILED. 0 passed; 8 failed
test people_actions::a_key_is_made_and_ended ... FAILED
test people_actions::a_person_lets_a_computer_in ... FAILED
...
test result: FAILED. 0 passed; 7 failed
assertion `left == right` failed: HTTP/1.1 404 Not Found
```

A page is saved by the app of today, by the command line, by a tool over MCP and by `page.save`. The value, the kind, the status and the author are the same, and so is the word of the refusal for a key that nobody may write. One thing differs: whoever may only read is not offered the tool over MCP at all, so they hear "no tool" and not `forbidden`.

The whole set after it:

```text
factkeep-contract 61 passed 0 failed
factkeep-core 213 passed 0 failed
factkeep-team 716 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 99 passed 0 failed
factkeep-server 41 passed 0 failed
factkeep 574 passed 1 failed
xtask 42 passed 0 failed
```

The one that failed is `shapes::the_shapes_that_the_browser_knows_are_those_of_real_answers`. The join 004f6f1 brought samples for the browser that do not have the `id` of a page yet. The branch of the past views has them already (a549ee3). With that change put in for one run, it passed. It is not in this commit, so that it is not made twice.

3.4, on 27 December 2026. First the tests, without the code:

```text
test names::a_property_a_view_and_a_choice ... FAILED
test names::a_page ... FAILED
test names::an_action_a_field_and_a_word ... FAILED
test names::a_tool ... FAILED
test names::nothing_is_said_of_another_space ... FAILED
test result: FAILED. 0 passed; 5 failed
  left: (400, "invalid")
 right: (404, "unknown_name")
```

Four of the five stopped at first because the test itself wanted a page at `reports/café`. `a_tool` failed for the right reason. After that was corrected, the first run with the code still found a mistake in a view of the test.

Tests of before expected `invalid` for an unknown field or choice, and `not_found` for an unknown page, property, choice, view or action. They expect `unknown_name` now, with the same status. A version, a task, a member, an `id` and a file that are not there are still `not_found`.

One test of before changed more. `lists::nothing_is_lost_from_the_rows_of_a_collection` sorts by a property that no page has, and this is refused now. The property is described first there, so the test still proves that no page is lost when nobody has a value.

The whole set after it:

```text
factkeep-contract 61 passed 0 failed
factkeep-core 213 passed 0 failed
factkeep-team 716 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 99 passed 0 failed
factkeep-server 42 passed 0 failed
factkeep 579 passed 1 failed
xtask 42 passed 0 failed
```

The one that failed is the same sample of the shapes as in 3.5.

After the review of 3.5, on 27 December 2026:

- **"Accents and capitals"** has other words, by the decision of the lead: an address has no accents, so no page could be at `reports/café`. It is about a property now. The case the other way round is new, "An address that no page can have".
- **A decision with a cookie** needs `shown`.
- **A yes that is written** is never answered with an error, if only the marks or the `id` could not be read or written after it. A test makes the file of the keys refuse the marks. The app of before had the same fault, and is tested too. For that, a test of `factkeep` may use `rusqlite`: see `xtask/src/boundaries.rs`.
- **Every action, with a cookie and a foreign origin or none**, is refused before its content is read. The test goes over the description, so a new action is in it.
- **The four answers with a secret** say `Cache-Control: no-store`. No log line, refusal or list of the test had a secret in it.

First the tests, without the code:

```text
test names::a_page_with_an_address_that_cannot_be ... FAILED
test page_actions::a_browser_says_what_was_on_the_screen ... FAILED
test page_actions::a_yes_that_counts_is_told_also_if_its_marks_stay ... FAILED
```

The last two in the list passed from the start. With the check of the origin taken out for one run, the first of them failed:

```text
test people_actions::no_action_is_taken_for_a_foreign_page ... FAILED
  left: (400, "invalid")
 right: (403, "forbidden")
```

The whole set after it, on the join with a549ee3:

```text
factkeep-contract 61 passed 0 failed
factkeep-core 213 passed 0 failed
factkeep-team 716 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 99 passed 0 failed
factkeep-server 42 passed 0 failed
factkeep 584 passed 1 failed
xtask 42 passed 0 failed
```

The one that failed expected `invalid` for a page at `/`. No page can have that address, so it is `unknown_name` now, by the new scenario. In the next run of the server's tests, only `page_actions::a_change_by_an_older_address_is_refused_and_by_the_id_it_is_done` failed. It started a second server before the first had ended, so the fault was in the test. Both tests that do this wait now, and they passed in 5 runs one after another. The sample of the shapes passes since a549ee3.

### 3.6 What changed in a page

First the tests, without the code:

```text
test changed::a_line_names_three_values_and_says_whether_the_text_changed ... FAILED
test changed::a_page_that_moved_is_compared_with_itself ... FAILED
test changed::a_damaged_version_takes_only_its_own_values_away ... FAILED
test changed::a_task_is_compared_with_what_was_there_before_it ... FAILED
test changed::the_journal_compares_with_the_version_before ... FAILED
test changed::today_compares_with_what_this_person_saw ... FAILED
test result: FAILED. 0 passed; 6 failed; 1 ignored; 0 measured; 538 filtered out; finished in 5.94s

assertion `left == right` failed
  left: Null
 right: Object {"more": Number(0), "text": Bool(false), "values": Array [Object {"name": String("price"), "now": String("1.50"), "was": String("1.20")}]}
```

Two of them failed first for a fault of their own: the one with a task sent an old number of its claim, and the one with a page that moved wrote to the address that the page had left without `anew`. Later the one with a damaged version had damaged only a letter, so the version could still be read. It breaks the stored JSON now.

After the code all six passed:

```text
test changed::a_page_that_moved_is_compared_with_itself ... ok
test changed::a_damaged_version_takes_only_its_own_values_away ... ok
test changed::a_line_names_three_values_and_says_whether_the_text_changed ... ok
test changed::a_task_is_compared_with_what_was_there_before_it ... ok
test changed::the_journal_compares_with_the_version_before ... ok
test changed::today_compares_with_what_this_person_saw ... ok
```

What it costs, with `cargo test --release` and `what_changed_among_1000_pages`: 1,000 pages of about 2 KB, each with 10 versions and all changed since the person looked. It is the middle of 41 answers over HTTP, in ms. "Without" is the same code that reads no versions. A second run with it, while other builds ran, was up to 1.7 times as slow.

| Answer | Without | With |
| --- | --- | --- |
| Today, 50 lines | 1.2 | 9.6 |
| Today, 200 lines | 2.6 | 36.3 |
| Journal, 50 lines | 4.2 | 10.3 |
| Journal, 200 lines | 13.8 | 41.4 |
| Today, 50 lines, one page has 1,000 versions | 1.1 | 12.1 |
| Journal, 50 lines, all about that page | 6.2 | 13.5 |

It grows with the lines that are shown, and not with the pages of the space. A page with very many versions costs more, because `history` gives all of them.

The whole set on 509c3a2 with this change. Clippy found nothing, and `cargo xtask check` ended with 0:

```text
factkeep-contract 61 passed 0 failed
factkeep-core 213 passed 0 failed
factkeep-conformance 3 passed 0 failed
factkeep-review 99 passed 0 failed
factkeep-team 777 passed 0 failed
factkeep-server 99 passed 0 failed
xtask 42 passed 0 failed
factkeep 610 passed 0 failed
```

## Not run

- The TypeScript in `web`: its tools are not installed here. A Rust test read the changed sample, and nobody ran the type check.

- `inbox` and `waiting` say how many there are, and have no `complete`.
- Parts 4, 5, 6.3 and 7: they are not built.
- The 11 browser tests in `walk::parts` and `walk::trial` that need the built parts of `web`.
- The comparison with a released description: there is no release yet, so `docs/openapi-1.json` does not exist. Only the rule that finds a break is tested.
- A server that speaks two protocols: there is only one so far. The function that decides is tested with the numbers 2 and 3.
