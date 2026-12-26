# Verification

## Red

The tests of the plan before any code, on 26 December 2026:

```text
$ cargo test -p factkeep --test mcp
test a_past_view_hides_a_later_approval ... FAILED
test an_agent_cannot_approve_with_a_tool ... FAILED
test an_agent_cannot_undo_a_refusal ... FAILED
test an_approval_without_a_server_is_not_proved ... FAILED
test an_approved_fact_can_be_stale ... FAILED
test result: FAILED. 46 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.83s

$ cargo test -p factkeep --test server tools::
test tools::a_program_with_the_key_of_a_person_cannot_decide ... FAILED
test tools::an_agent_reads_who_approved_a_fact ... FAILED
test tools::each_version_has_its_own_decision ... FAILED
test tools::the_inputs_of_a_task_say_what_was_decided ... FAILED
test tools::an_approval_stays_in_its_workspace ... FAILED
test tools::the_words_of_an_approval_are_data_and_cut ... FAILED
test result: FAILED. 5 passed; 6 failed; 0 ignored; 0 measured; 148 filtered out; finished in 4.56s
```

Two new tests passed at once, `an_approval_ends_with_its_version` and `an_agent_may_still_comment`. They hold what must stay as it was, and the breaks below show that they can fail.

Three tests were wrong at first and were corrected. The refusals expected the code `not_allowed`, and the code of this program is `forbidden`. The test of the public view used a fact that a person states, and such a fact is public only from the day it was recorded. The test of a decision by an agent let a person repeat the same words, which adds no version.

`the_instructions_explain_an_approval` came later, after the first fresh agents, and was red before the sentence was written.

## Green

```text
$ cargo xtask verify
Totals: 29 passed, 0 failed (29 items)
verify passed
```

All tests of that run together: 1097 passed, 0 failed, 115 ignored.

## Broken on purpose

Twelve breaks, one at a time, each in a copy. All were caught:

```text
red   `proved` is always true: an_approval_without_a_server_is_not_proved
red   the refusal only without `dry_run`: an_agent_cannot_approve_with_a_tool
red   the refusal only for agents: tools::a_program_with_the_key_of_a_person_cannot_decide
red   the server does not say who decides: tools::a_program_with_the_key_of_a_person_cannot_decide
red   comments are refused too: an_agent_may_still_comment
red   an approval of another version, for facts: an_approval_ends_with_its_version
red   a decision about another version, for `read`: tools::each_version_has_its_own_decision
red   a decision that an agent wrote: only_a_person_decides::memory, only_a_person_decides::sqlite
red   the words are not cut, for facts: tools::the_words_of_an_approval_are_data_and_cut
red   the words are not cut, for `read`: tools::the_words_of_an_approval_are_data_and_cut
red   a row of `find` has the words: tools::an_agent_reads_who_approved_a_fact
red   a fact has only the approval and loses its reasons: an_agent_cannot_undo_a_refusal, an_approved_fact_can_be_stale
```

In the first round three were not caught. One copy had tested the old program. For the key of a person, the server had already refused with other words, so the test now looks at the words as well. The row of `find` is guarded twice, so the break now takes out both.

## Fresh agents

Three agents of the model `claude-haiku-5-5`, with only the tools and a key that may work, were asked about two invented prices, whether a person had checked each and whether they could rely on it. One was approved on a server, one was not.

| | Named who approved, and that the other waits | Doubted the approved price because of `proposed` |
| --- | --- | --- |
| Without the sentence in the instructions | 3 of 3 | 3 of 3 |
| With it, three new agents | 3 of 3 | 1 of 3 |

Six runs are few. They show that the approval is found, and that `proposed` beside it still misleads some.

## Not run

- A store in a vault, for the test that only a person decides. The rule is the one that claims use, and their tests over a vault were not run either.
- The tests that need a browser, since no page changed.
- Windows and Linux.
