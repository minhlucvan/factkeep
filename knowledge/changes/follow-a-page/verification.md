# Verification

## Red

**1.1 and 1.2,** `cargo test -p factkeep-contract --no-fail-fast`, with the type `Steps` written and nothing registered:

```text
steps::tests::only_a_team_writes_steps: assertion failed: is_kept(&at) && belongs_to_tasks(&at)
steps::tests::steps_are_read_as_they_were_written: left: None, right: Some("_steps")
work: Task: unknown field `stays`, expected one of `key`, `place`, `stands`
lib:    FAILED. 69 passed; 2 failed
shapes: FAILED. 8 passed; 1 failed
```

**2.1 and 2.2,** `cargo test -p factkeep-core --lib steps::`, with functions that give nothing:

```text
test result: FAILED. 0 passed; 18 failed; 239 filtered out
```

The first rule failed one of them for a real reason: the fields above a page left an empty line in the words that are compared, so each page with fields was older at once.

`a_large_page_is_read_quickly` came later. The first rule needed more than 30 seconds for one line of 340 KB, and was stopped by the alarm.

**The table of words and "nobody signs",** with a function that gives nothing: 23 passed, `that_nobody_signs_is_said` failed. Another person in a role made the steps older from the start, because the words of whole pages are compared.

**3.7,** `cargo test -p factkeep-team --test playbooks -- stop`, with the new promise and the old check:

```text
a_person_stops_a_run: Forbidden { what: "stopping a run", needs: Approve, has: Work }
no_agent_skips_or_stops: your key may work, and stopping a run needs approve: ask a person who may
test result: FAILED. 0 passed; 4 failed
```

**3.1,** `cargo test -p factkeep-team --test following`, with functions that only say "busy":

```text
test result: FAILED. 0 passed; 36 failed; 18 ignored
```

**3.2,** the same command, with starting, giving and done as functions that only say "busy". The 36 are those of 3.1:

```text
test result: FAILED. 36 passed; 28 failed; 32 ignored
```

**3.3 and 3.4,** each with functions that only say "busy". One of the 13 new tests of 3.3 passed at once, that of an agent on trial, because the rule for it holds for every task:

```text
test result: FAILED. 68 passed; 24 failed; 46 ignored
test result: FAILED. 92 passed; 12 failed; 52 ignored
```

**3.5,** with the new shapes left empty: the six new tests and a harder one for a place that is gone fail, each over both stores.

```text
test result: FAILED. 104 passed; 14 failed; 59 ignored
```

**3.9,** without any code: `a_result_gets_the_properties_of_its_list` fails over both stores. The test that nothing else changes passes at once, as it must.

```text
test result: FAILED. 120 passed; 2 failed; 61 ignored
```

**3.6** is a test of what is there already, so it was green at once. The breaks below say whether it sees anything.

**4.0b, the words of two refusals.** On the join with mandates, `acddd78e`, the whole team suite with the two new checks and without the change: 1,093 passed, 4 failed, 498 ignored. The four are two checks in two stores:

```text
only_a_person_who_may_approve_decides::memory  following.rs:399
your key may work, and saying yes or no to steps needs approve: ask a person who may
only_whose_step_it_is_sends_back::memory  following.rs:1284
the work is at `step-2`, and `step-9` is no step before that: name an earlier one
```

**4.0, the role of an action.** `cargo test -p factkeep-server --lib -- the_role_of_an_action`, before the change:

```text
test api::table::tests::the_role_of_an_action_is_the_one_that_its_rule_names ... FAILED
run_stop needs Some("work")
```

**The login of a computer.** After that change two tests of the base failed, and they were right. `a_login_works_and_decides_nothing` got 404 for `/v1/team/stop` where it wants 403, and `the_rules_that_the_server_holds_are_in_the_list` got 400 for `/v1/do/run.stop`. A computer's login has the name of its person and may write, so an agent there could stop a run in that name. The new test of all five actions failed at `run.give`, which was let through. No old test was changed for this.

**4.1 to 4.3** were written before the server could be built, so their tests were first run together with the code. Eight failed then, all for mistakes in the tests: an old field name, an agent's key with `approve` that cannot be made, a workspace that is not there, a refusal with 409 where the test said 400, two works with the same name for their news, and work that was sent back and claimed again. The breaks below show that they find mistakes.

**4.4, the mends after a second reader.** The new tests were run before the code: seven in `following` failed, each in memory and in SQLite, and one in `between`. They said:

- `a_step_for_a_person_is_no_task_to_claim`: Ana's login was offered the step
- `a_skipped_yes_signs_nothing`: the plan from before the skipped yes was not shown
- `a_part_belongs_to_the_yes_of_its_step`: the page of the part stood where its agent chose
- `a_part_that_ends_late_stays_with_the_work`: the run did not show it
- `a_place_by_which_agents_work_needs_a_yes`: the reading said nothing
- `the_work_goes_on_without_a_dropped_step`: `(Running, step-2)`, wanted `(Waits, step-3)`
- `a_last_step_that_was_dropped_ends_the_work`: `(Going, Running)`, wanted `(Skipped, Done)`
- `a_person_chooses_a_place_while_ana_signs`: a choice was written after the signature

Two more came up on the way, each red before its mend. With a dropped step, Ana could sign while the step after it was still open. And below a page with a very long address, the push was refused with words about "the list".

**4.5,** on the merge with `68fae413`, `cargo test -p factkeep-team --test following --test handing_in`. Each failed in memory and in SQLite:

- `no_mandate_signs_a_step`: the mandate accepted version 2 of `news/old`, which Ana had still to sign
- `a_mandate_from_a_step_waits_where_it_stands`: the run gave no reason, and the mandate was among what the signature is about
- `a_plugin_that_was_a_draft_brings_them_too`: no mandate was handed in. This was so without a page to follow too
- `a_signed_plugin_brings_its_mandates`: its first red had a mistake of the test. With the right names it was seen to fail only by taking the rule out again, see the breaks

**4.6,** `cargo test -p factkeep-core --lib steps::` and `cargo test -p factkeep-team --test following --test shapes`, with the new shapes left empty:

```text
core:      FAILED. 21 passed; 5 failed
following: FAILED. 142 passed; 18 failed; 80 ignored
```

The 18 are nine tests, each in memory and in SQLite. Two are older ones that now want a name where an address stood. `a_place_that_means_something_else_by_a_sign` passed at once, because no page had a sign yet; the breaks show that it sees something. Later `nobody_hears_of_work_that_they_may_not_read` was made stricter and failed again: the line of the work was gone, but the line of its page still told that it was made.

**4.7,** `cargo test -p factkeep-team --test following`, with the new field left empty: 164 passed, 6 failed. `what_came_with_sending_it_back_is_no_result`: the second page of the same name was a conflict with the first one. `only_a_new_page_goes_with_sending_it_back`: the page of the return was among the results. The first form of `a_result_that_rests_on_what_was_sent_along_brings_it` had a mistake of the test: a draft cannot be an input, so a fact names it now. Two passed at once: a page handed in again, because nothing went away yet, and the mandate. The breaks show what they see. In the app, `a page that came with sending the work back is linked there by its title` was red, because no list names a draft.

## Green

**1.1 and 1.2,** the same command: lib 71, `earlier` 4, `shapes` 9 and `tree` 14 passed, none failed. `cargo check -p factkeep-team --tests` finishes, so the shapes fit the code that builds them. The shapes test leaves out each optional field in turn, so runs, tasks and drafts of before are read as they were.

**2.1 and 2.2,** `cargo test -p factkeep-core`: lib 262, `steps` 1, `folder` 18, `links` 7, `power` 3, `unshown_words` 1, `views` 1, none failed. 4,000 random pages are read in each run. Clippy finds nothing in the two crates, `cargo check -p factkeep-team --tests` finishes, and `cargo xtask check` passes.

**3.7,** `cargo test -p factkeep-team --test playbooks`: 108 passed, none failed. Over a vault, the two tests about stopping passed too.

**3.1,** `cargo test -p factkeep-team`: 829 passed, none failed, in memory and in SQLite. The 18 tests of `following` passed over a vault too. Clippy finds nothing.

**3.2,** `cargo test -p factkeep-team --test following`: 66 passed, and the same 33 tests over a vault passed. Clippy finds nothing.

**3.3 and 3.4,** `cargo test -p factkeep-team --test following --test placing --test shapes`: 106, 40 and 9 passed. `cargo test -p factkeep-contract`: 100 passed. Clippy and `cargo xtask check` find nothing.

**3.5, 3.6 and 3.9,** `cargo test -p factkeep-team --test following --test following_random --test placing --test playbooks --test day --test shapes`: 122, 2, 40, 108, 48 and 9 passed. `--test between`: 31 passed. The random test passed 11 times in a row. The 53 tests up to 3.4 and the nine that came or changed after them passed over a vault too. Clippy and `cargo xtask check` find nothing.

**On the base e726e20:** `cargo test -p factkeep-contract -p factkeep-core`: 435 passed. Ten test programs of `factkeep-team`, one by one (`following`, `following_random`, `between`, `placing`, `playbooks`, `day`, `shapes`, `workspace`, `hardened`, `moving`): none failed. This base keeps the mark of a box apart from its words, so a live part inside a step counted as its words. Two tests saw it, and a third one holds it now.

**Parts 1 to 3 together,** the whole of `cargo test -p factkeep-team` on `3a117e31`: 921 passed, none failed, 412 ignored. The ignored ones are mostly the same tests over a vault, and were not run on this base.

**On the base 91aa062, the third join:** `cargo test -p factkeep-contract -p factkeep-core`: 459 passed. The whole of `cargo test -p factkeep-team`: 995 passed, none failed, 448 ignored. What only a person does has one list on this base, so four entries came to it: who does a step, a step that is done, the place of a result, and signing. Stopping a run needs a person who may write there too. The first run failed on `only_the_person_it_names_signs`, because an agent was refused before anything said whose yes it was. That order went back, and the refusal now has both.

**4.0b.** `cargo test -p factkeep-contract -p factkeep-core -p factkeep-team` on the join with mandates, `acddd78e`: 1,583 passed, 0 failed, 499 ignored. Clippy with all targets of the three: nothing.

**On the sixth join, `30b5d846`.** All 45 test programs of contract, core and team ended well: 1,599 passed, 0 failed, 505 ignored. `cargo clippy --all-targets` of these three, the server and the command line: nothing. The server and its tests compile, and did not run yet.

**4.0 to 4.3, on the base `d2f61597`.** The whole server suite, each of 704 tests once, in two lanes: 591 passed, 0 failed, 113 ignored (they need a browser or write a file). After that only one test was made sharper, and `following::`, `tools::` and `shapes::` ran again: 42 passed, 0 failed. Unit tests of the server: 124 passed, 0 failed, 1 ignored. `cargo clippy --all-targets` for contract, core, team, server and command line: nothing.

The server was killed 8 times within each of a start, a signature and a return. Counting the one that nobody disturbed: 6 whole and 3 nothing, 2 and 7, 5 and 4. Never a part.

The tools have at most 10,000 characters, by the test `the_tools_are_short`.

**4.4, the mends after a second reader.** Contract, core and team: 45 programs, 1,617 passed, 0 failed, 513 ignored. The 69 tests of `following` over a vault passed too. After that only a check without use was taken out of `place_result` and a test added to `between`: `following` and `between` ran again, all passed. Clippy with all targets of the three: nothing.

**4.5, on the merge with `68fae413`.** Contract, core and team: 49 programs, 1,747 passed, 0 failed, 570 ignored. The tests of `following`, `handing_in` and `placing` over a vault passed too: 72, 17 and 20. Clippy with all targets of the three: nothing.

**On the seventh join, `f6347c7c`.** Contract, core and team: 49 programs, 1,747 passed, 0 failed, 570 ignored. Clippy with all targets of the three and `cargo xtask check`: nothing.

**4.6, on `9f4c3a3d`.** Contract, core, app and team: 65 programs, 1,898 passed, 0 failed, 585 ignored. After the last two cases core and team again: 48 programs, 1,654 passed, 0 failed, 581 ignored. Clippy with all targets of core and team, and `cargo xtask check`: nothing. `tsc` over the whole of `web/`: nothing. `vitest` over `app/today`, `app/work` and `client`: 16 files, 114 passed. Both ran in a copy, with the packages of another worktree.

**4.6, on the tenth join, `ae222c7c`.** Core and team: 48 programs, 1,654 passed, 0 failed, 582 ignored. Server and command line: 13 programs, 878 passed, 1 failed, 166 ignored. The one was the new sample `work_news` in `web/client/shapes.test.ts`, which had a wrong address. With it corrected, the tests of the shapes, of work and of the description: 19 passed, 0 failed. `docs/openapi.json` is written anew. Clippy with all targets of core, team, server and command line, and `cargo xtask check`: nothing. `tsc`: nothing. `vitest` over all of `web/`: 89 files, 540 passed.

**How long Today takes** for a person who has seen none of the work, on SQLite, in a build that is not optimized: `cargo test -p factkeep-team --test speed -- news_of_works --ignored --nocapture`. Each work has ten steps, all done by an agent.

| Works | All seen, median | All new, median | All new, 99% under |
| --- | --- | --- | --- |
| 50 | 0.4 ms | 53 ms | 85 ms |
| 100 | 0.9 ms | 106 ms | 117 ms |
| 200, of which the newest 100 are read | 2.2 ms | 120 ms | 437 ms |

Other programs were at work at the same time.

**4.7.** The whole of `cargo test -p factkeep-team`: 39 programs, 1,281 passed, 0 failed, 588 ignored. After that one place was written in another way for Clippy, and `following` ran again: 174 passed. Contract and core passed with the change. Web: 570 passed.

## Breaks on purpose

Each of 26 changes to `crates/core/src/steps*` was made alone in a copy, and at least one test failed:

- **Who:** a name inside another word, a role in small letters without "the", the first of two with one name, the last name, a name in the words of a link, a role of the page itself forgotten, the page that filled a role forgotten
- **What:** live parts and questions read, quotations read, code left out in silence, 21 steps, a dead link in silence, the place of a result taken as a page to use, no article before a place
- **Yes:** an agent signs, an agent's yes in silence, "nobody signs" in silence, "says yes" not known, "designs" taken for "signs"
- **How it stands:** fields make steps older, the target of a link does not count, a number before a line does not count, a return opens one step only, a run waits for nobody, a run counted by its number alone
- **Time:** all text before a word is read again at each word

**3.1:** 12 of 13 changes to reading and deciding failed a test: one that is out does a step, a try writes, each reading is a version, a changed line that is no step is forgotten, the words compared with the wrong version, each new version makes older, nothing makes older, linked pages forgotten, a page that moved on is read, an agent decides, steps by hand, Today silent. The 13th, a lower role in `decide_steps`, changes nothing, because `review` asks for the role again.

**3.2:** 20 of 23 changes to starting, giving and done failed a test. One did not build. Without the refusal for a run that was stopped, the tests passed, because its tasks are over too: a test now looks at the reason. Offering a yes to whoever claims changes nothing, because the claim is refused.

**3.3:** 20 of 22 changes to drafts and signing failed a test, two of them left over from 3.2. The other two have a second guard: a store takes no two writes for one place, and a yes asks for the right by itself.

**3.4:** all 10 changes to sending back failed a test, three of them only after new cases: a person who sends it back often, someone else at the yes, and an agent without a claim.

**3.5:** 18 changes to the list, the story, Today and the counts. 16 failed a test at once, and two after new cases: a page that comes back from the trash after the signature, and a step that nobody ever began.

**3.6 and signing at the same moment:** the random test misses nothing that `following` catches, but it did not see at first that someone changed a result between the look and the signature. It does that on purpose now. Four new tests in `between` let someone act before each single call to the store while Ana signs: a result changes, its place is taken, the work is stopped, or it goes back. All four expectations of a signature failed a test when they were left out.

**3.9:** all 4 changes to the properties failed a test.

Three were not caught at first: code left out in silence, a name in the words of a link, and a number before a line. Each has a test now.

**4.1 to 4.3 and the login of a computer:** 15 changes to the server, each alone. 14 failed a test at once: no people, no links, an old address for reading, deciding and starting, nothing that waits for me, the same part again, a start, a list and a show of a page over MCP, a return without its claim, and the refusal of a computer's login left out at each of its three places. The 15th, a day that says it is complete while more waits for me, failed one after the test was made sharper.

**4.4:** 9 changes to the mends, each alone. Seven failed a test. One only offered the step of a person, and the claim refuses it all the same. The last one took out the check that the run did not move while someone chooses a place. It had no use, because a skip and a stop move the yes too, so it is gone, and a test holds the skip.

**4.5:** 7 changes, each alone, and each failed a test: a mandate that accepts before the signature, a mandate in the signature and in what the run shows for it, a yes at the place of a mandate, a plugin that brings nothing when it is placed and when it is signed, and a mandate as a draft.

**4.6:** 19 changes to the team, each alone. 17 failed a test at once. Two failed one only after new cases: an address in the line of the person who started a work, and the question of an agent that was changed. Both breaks of the server failed `the_app_gets_the_look_and_the_news_of_work`: no look for the news of work, and none for the pages to follow. The rule for the page that a work follows was red before its code: Dora, who may not read that page, heard of both works.

**A yes before the signature, 2026-12-28.** Cleo, who may approve and does not sign this work, could say yes to one result of it with a place of its own. It stood there, approved, before Ana had signed. `cargo test -p factkeep-team --test following` without the refusal, on fc42722a with the first test:

```text
a_yes_to_a_result_does_not_pass_the_signature: called `Result::unwrap_err()` on an `Ok` value:
  Decided { …, stands: Some(Dependency { key: Key("news/early"), version: Version(1), id: None }), … }
test result: FAILED. 160 passed; 2 failed; 81 ignored
```

With all four tests and the refusal switched off, over both stores: three of them fail, and so does `an_agent_does_not_choose_the_place`, whose last part said that a yes to the draft alone is taken and now says that it is refused. The fourth new test, for work in which no signature comes, passes at once, as it must.

```text
test result: FAILED. 160 passed; 8 failed; 84 ignored
```

One yes stays: a step of an agent on trial waits for a yes before the next one begins, and without it that work would stand still for good. It puts the draft nowhere, and naming a place with it is refused.

With the refusal, `cargo test -p factkeep-team`: 1275 passed, 0 failed, 585 ignored (over a vault).
**4.7:** 7 changes, each alone. Six failed a test: all drafts go along, also a result from before; a result that rests on one brings nothing; cites are left out; what such a page cites itself is left out; the rule of mandates without drafts (`nothing_of_our_own_is_ever_covered`); and that rule without the claim of whoever writes (`no_mandate_accepts_what_was_sent_along`). The seventh hid drafts only from the look at the claim and failed nothing, because no mandate covers anything below `sys/` in the first place. So that place has the guard now.
**4.8:** nine changes to the team, each alone: the page of the work and the page that it follows not asked, work in the trash, a text with many properties, a word that means something else in the list, a sign that the author chose, a cover, a mandate, and results of other tasks. Eight failed a test at once. The ninth, a sign on a mandate, failed one after `a_mandate_from_a_step_waits_where_it_stands` looked at the words too.

## 4.8 What the design shows in lists

**Red**, with the three rules switched off, in memory and in a file:

```text
$ cargo test -p factkeep-team --test following
test the_list_says_what_a_work_is_about::memory ... FAILED
test a_signed_result_has_a_sign::memory ... FAILED
test a_result_without_a_place_is_found_by_who_may_read_the_work::memory ... FAILED
  left: []
 right: [Key("sys/drafts/2026-03-01-a2380e4194bc/step-1/1"), ... step-2/1, ... step-3/1]
test a_list_without_them_changes_no_word::memory ... FAILED
  left: "Milk costs 1.20"
 right: "---\nicon: doc\ncolor: grey\n---\n\nMilk costs 1.20"
```

**Green:** the whole of `cargo test -p factkeep-team`: 1,273 passed, 0 failed, 584 ignored. The four new or changed tests and two more over a vault: 6 passed. Clippy with all targets of the team: nothing.

**Tests that ask for something else now.** A signed result has a sign above its words, so `a_list_without_them_changes_no_word`, `ana_signs_all_of_it_in_one_commit` and `following_random` take exactly this sign off before they compare every word.

**A promise that got an exception.** `saved-index` said that a draft is in no search. The design finds "What is new in release 13, in Release 13", and the design counts. So a search says results of work beside its pages. They are not in `found` and not in `total`, and `A draft waits` holds for every other draft as before.

**The server part of 4.8** and its tests are written, and neither compiled nor run: `drafts` in `crates/server/src/listing.rs`, `a_search_finds_a_result_with_its_work_and_no_list_does`, and the samples in `web/client/shapes.test.ts`. `docs/openapi.json` is not written anew. On this base the server does not give the team its walls, so who may read is only tested in the team.

**Let on is not approved.** The yes to a step on trial was stored as `approve`, so the next agent got the draft as approved before the signature. Red first, over memory and SQLite:

```text
what the claim says of it: [Some(Decision { act: Approve, by: Some("people/ana"), why: None })]
it is handed on as approved, and Ana has not signed
```

It is an act of its own now, `let_on`. So each program that asks for `approve` leaves it out without knowing of it, and only the rule by which a step goes on takes both. `cargo test` for contract, core, app, review, mcp and team: 2,061 passed, 0 failed, 602 ignored (over a vault).

**A finished work says who signed it.** Red in the app, `web/app/page/beside.test.tsx`: `expected 'Week 53 Draft, only you wrote here Ap…' to contain 'Writes the report'`, 3 failed. Green with the steps in the panel, "Signed by" and no "Approve".

**The same in a browser.** `a_page_becomes_steps_and_work_follows_them` was red on the old screens (`this never came: … startsWith('Signed by Ana')`) and is green on the new ones, on the page of the work and beside another page.

## Not run

- `every_door_says_that_a_draft_is_not_signed_yet` in `crates/cli/tests/server/following.rs`, and the lines for `let_on` in the server and the command line: written, and neither compiled nor run. In `docs/openapi.json` three values were added by hand
- `no_door_lets_a_yes_pass_the_signature` in `crates/cli/tests/server/following.rs`, which asks `/v1/team/review`, `page.decide`, the page for decisions and the command line: written, and neither compiled nor run. No tool of an agent gives a yes. A mandate is held by `no_mandate_signs_a_step`
- 4.7: the tests over a vault, those of the server, among them that `docs/openapi.json`, where one field was added by hand, is what the server writes, and the walks

- The server part of 4.4 and its tests in `crates/cli/tests/server/following.rs`: written, and neither compiled nor run. The same for the table of the server, where the merge had a conflict

- The wall for the news of work and pages in a running server: the rule is tested in the team, but on this base the server does not give the team its walls
- 3.8, the wall: the base has the rule of who reads a page, but the list of what each place below `sys/` is about is only on `keep-one-tree`, and the team does not ask the walls yet
- The tests over a vault on the bases e726e20 and 91aa062
- `cargo xtask verify` and the walks in a browser
- The tests of `web/`: `tsc` and `vitest` are not in this worktree. `Today` got the list `mine` in `web/client/shapes.ts` and its sample
- Whether agents still pick the right tool with the new words. That is a paid trial
- Refusing to read steps while nobody can say where links lead: no test brings the server into that state

### In the eighth join, 2026-12-28

On a9760a54, which holds work that follows a page, the manual, what a policy says, the map without held mandates and the mends of mandates: `cargo xtask verify`: passed, 3,436 tests, 0 failed. All walks on a release build: 153 passed, 2 failed.

- `a_policy_says_which_version_holds`: the test looked for `v=1` in the text of the page instead of in its address. The page was right.
- `what_others_wrote_does_nothing`: stood still once for three minutes while other programs were at work, and passed 7 times in a row by itself. Why it stood still is not known.

With the test mended, all walks again: 155 passed, 0 failed, in 186 s.
