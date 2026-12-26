# Verification of tasks 1.1 to 1.7

**A tip was called a playbook when this was written,** and this plan was called `learn-playbooks`. The text and the outputs below stay as they were. The end tells of the change of the name.

The page of task 1.6 has a part of its own at the end. For 1.8 the rules and the harness exist, in `evals/playbooks`. No agent with a model has run it.

## Red

Before the engine knew playbooks, 34 of the 36 tests over memory and SQLite failed:

```text
$ cargo test -p factkeep-team --test playbooks --no-fail-fast
called `Result::unwrap()` on an `Err` value: Invalid("`prices/playbooks/a` is not an artifact: its value must be {\"_artifact\": {…}}")
```

`one_that_cannot_help_stops_nobody` passed, since it only checks that nothing goes wrong.

Then the folder, before it had such files:

```text
$ cargo test -p factkeep-team --test workspace --no-fail-fast
test a_playbook_that_cannot_be_read_stops_the_push ... FAILED
test an_agent_reads_what_was_learned ... FAILED
playbooks.md: No such file or directory (os error 2)
test an_agent_writes_a_playbook_in_its_folder ... FAILED
test result: FAILED. 24 passed; 3 failed
```

And the command line and the tools:

```text
$ cargo test -p factkeep --test server learn
test playbooks::an_agent_with_only_tools_learns ... FAILED
test commands::an_agent_learns_for_the_next_task ... FAILED
```

The rules in `crates/core/src/playbooks.rs` and the refusal in the contract were written together with their own tests, so those tests had no red run. The breaks below stand in for it.

## Green

`cargo xtask verify` passed. The tests of playbooks also passed over a vault: `cargo test -p factkeep-team --test playbooks -- --ignored vault`, 18 passed.

## Broken on purpose

| Change | Noticed by |
| --- | --- |
| A playbook may lie anywhere | `a_playbook_is_in_a_folder_of_its_own`, `a_part_has_no_words` |
| Others get what nobody approved | `a_better_version_waits` |
| The writer gets its older proposal after a refusal | `a_refused_version_does_not_end_an_approved_one` |
| One refused result does not count | `one_refused_result_counts_more_than_the_others` |
| Five failures do not end it | `five_in_a_row` |
| An approval does not bring it back | the same |
| An open result counts as failed | `a_result_is_approved` |
| Decisions of agents count | `nobody_decided_yet` |
| A playbook may move during the claim | `a_person_refuses_a_playbook_while_the_agent_claims` |
| More than five are given | `many_playbooks_fit` |
| Playbooks of other places come too | `a_playbook_belongs_elsewhere` |
| A version that does not exist can be used | `an_agent_names_what_it_never_had` |
| `used` without a claim is dropped | the same |
| The demand is not checked | `a_task_demands_a_playbook` |
| What was learned is a result | `a_result_is_approved` |
| Results of a refused playbook are not listed | `a_playbook_was_wrong` |
| They stay listed after a new decision | the same |
| The same decision again counts for nothing | the same, `five_in_a_row` |
| One that nobody can read stops the claim | `a_damaged_playbook_stops_nobody` |
| The words of a playbook are not quoted | `an_agent_reads_what_was_learned` |
| An old `playbooks.md` stays in the folder | the same |
| A push whose answer was lost is sent twice | `an_agent_writes_a_playbook_in_its_folder` |
| The tool does not say that a playbook is needed | `an_agent_with_only_tools_learns` |
| The tool drops what was used | the same |
| The inbox hides the results in doubt | `an_agent_learns_for_the_next_task` |

Two of them, the moving playbook and the damaged one, were missed at first. Their tests were written then.

## The guides

`crates/cli/tests/documents.rs` runs every command of the guides, so a playbook really comes back in `docs/for-agents.md` and really is approved in `docs/agent-team.md`. The guides were written after the program, so they had no red run. Broken on purpose:

| Change | Noticed by |
| --- | --- |
| The guide names version 2 of a playbook that has one | `every_document_works_as_written` |
| Its second task lies in another scope, so nothing comes back | the same |

## Speed

One run in a release build over SQLite, on a shared Mac, with 100,000 finished tasks. Each of them used one of 20 playbooks:

| What | Median |
| --- | --- |
| A claim where no playbook fits | 5.9 ms |
| A claim where these 20 fit, each used by 5,000 tasks and judged 100 times | 46 ms |
| The first such claim after a start | 73 ms, one measurement |
| The inbox of a person | 33 ms |

The time grows with the number of tasks that used the playbooks that fit, because each one is counted again.

## The page of playbooks (1.6)

Red, before the page was there. `Team::doubted` and the field `used_by` stood empty, so that the tests could be built:

```text
$ cargo test -p factkeep-team --test playbooks
test result: FAILED. 34 passed; 4 failed; 19 ignored
assertion `left == right` failed: whoever reads may know it
  left: []
$ cargo test -p factkeep --test server pages::
test result: FAILED. 8 passed; 5 failed
$ cargo test -p factkeep --test server app::
test result: FAILED. 22 passed; 2 failed
$ cargo test -p factkeep --test server walk::a_person_decides -- --ignored
the walk `playbooks` failed after `it began`: the page shows the playbooks of one scope — never: a button “Playbooks”
```

Green, with the tests that came later:

```text
$ cargo test -p factkeep-team --test playbooks       38 passed, 19 ignored
$ cargo test -p factkeep --test server pages::       13 passed
$ cargo test -p factkeep --test server app::         24 passed
$ cargo test -p factkeep --test server walk::a_person_decides -- --ignored   1 passed
```

I also looked at it in a browser, wide and as narrow as a phone. That showed a waiting playbook on the board as raw JSON. The board now says that it is a playbook and leads to its words, and the walk checks it.

Broken on purpose, 27 changes. The walk runs only where Chrome is, and not in `cargo xtask verify`:

| Change | Noticed by |
| --- | --- |
| Copies of one agent count twice; only the newest holder of a task counts | `the_list_says_who_used_it` |
| The scope is not applied, or the start of a name is enough | `an_agent_reads_what_was_learned_and_what_is_in_doubt`, the walk |
| The text hides a doubt on the board or on the result, or names it twice | the same test |
| The text says that all agents get a proposal, or leaves out who used it | the same test |
| The words of a playbook are not quoted | `stored_words_stay_in_their_place` |
| The newer words are left out; doubts of other results stand on a page | the test and the walk |
| The choice loses the other scopes; what waits does not come first; no owner | the walk |
| A decision goes to another version, on the page of playbooks or for a result in doubt | the walk |
| Typed words are lost when something changes; the page does not follow; a refusal needs no reason | the walk |
| The board leads to the newest version, names a doubt twice, or shows a playbook as code | the walk |
| Every version is in doubt; one whose source moved can be kept | the walk |
| Who may only read gets buttons; the page does not say why nobody gets a playbook | the walk |

Two of them were missed at first: the newest holder, and every version in doubt. Their tests are stricter now.

## The harness for 1.8

`evals/playbooks/roundtest.py` proves it without a model: right numbers worked out by hand, made-up results for each line of the verdict, and a stand-in agent with seven planted faults. The first run had two failures, both in how a number is read from a text. One was a fault, and it is repaired. The other was a case that asked for a guess, and it was replaced by another case.

Broken on purpose, in `second_round.py`:

| Change | Noticed by |
| --- | --- |
| Harm starts at 7 lost tasks and not at 6 | Nothing at first. Now "the words for 6 of 120 are harm" |
| 15% more tokens are allowed | "11% more are not" |
| Noise is added to each drawn mean | "the arms of a seed stay together" |
| A store room counts whole | "the numbers of `rent`". After that the search for a task never ended, and I stopped it by hand |
| The words "notes did better" are never said | "a gain, and notes are better" |
| `none` works with the agent that wrote the playbooks | "a clerk who learns" |
| No correction is asked for | the same |
| The newcomer gets no notes | the same |
| The second round is not judged | the same |

The stand-in ignores the options of `claude`, so the sandbox, the limits and the count of real tokens are not proved here.

## Not run

- Linux and Windows. The page of playbooks only in Chrome.
- The page of playbooks and the results in doubt with very many tasks. They read what the inbox reads, but nobody measured them.
- Real agents. Whether playbooks help at all is not known: that is task 1.8.

## The change of the name

26 December 2026, part 1 of the plan `run-playbooks`. What this plan built is now called a tip, everywhere. No alias stays.

**Red first.** The test for the old name came before the change, and failed because `_tip` was not known: `ReservedValue { key: Key("prices/tips/a"), name: "_tip" }`.

**Breaks on purpose,** each noticed by `the_old_name_is_refused_and_says_the_new_one`:

- the old name gets only the general refusal
- the old name is taken as before
- it is refused only in a folder `playbooks`

**The trial has the same tasks.** The tasks of the seeds 2000 to 2010 were made with the harness before and after, and are the same. For that the text that starts the random numbers keeps the old word. Beside that and its comment, `second_round.py` differs only in the word. `roundtest.py`, with invented clerks and no model, passed: 90 checks.

**One order changed, and no rule.** The last thing that orders the tips of a claim is their key. `playbooks/g` came before `prices/...`, and `tips/g` comes after it. So where all else is equal, a tip for the whole workspace now comes after one of the area `prices`. The test `many_tips_fit` expects that now. The trial has all its tips in one scope, so it is not touched.

The session that leads this work agreed with both: the changed order, and the old word in that text.

**The full check,** after the merge of 433ea7e:

```text
$ cargo xtask verify
== format
== lint
== checks
== tests
== specs
Totals: 31 passed, 0 failed (31 items)
verify passed
```

1,370 tests passed, 0 failed, 180 were ignored. The 15 walks in a browser are among the ignored ones. They were run by themselves, and all 15 passed.

**Not run:** the trial, and any agent with a model.
