# Verification

## Red

With the fields in the task and nothing that uses them, on 26 December 2026:

```text
$ cargo test -p factkeep-core -p factkeep-team --no-fail-fast
test scopes::tests::the_newest_approved_version_applies ... FAILED
test scopes::tests::pages_come_from_the_workspace_down ... FAILED
test scopes::tests::a_scope_is_a_key_and_all_below_it ... FAILED
test result: FAILED. 85 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
     Running tests/scopes.rs
test result: FAILED. 8 passed; 32 failed; 19 ignored; 0 measured; 0 filtered out; finished in 1.09s
     Running tests/workspace.rs
test a_page_that_is_no_text_is_named ... FAILED
test a_page_cannot_pretend ... FAILED
test an_agent_reads_its_scope ... FAILED
test result: FAILED. 21 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s

$ cargo test -p factkeep --test server --test mcp --no-fail-fast -- scope
write: {"commit":3,"facts":[{"key":"reports/may","version":1}]}
test an_agent_that_holds_a_task_stays_in_its_scope ... FAILED
test scopes::a_whole_task_with_a_scope ... FAILED
test scopes::a_program_cannot_step_out_under_another_name ... FAILED
test commands::an_agent_stays_in_the_scope_of_its_task ... FAILED
```

The 8 that passed say what stays as it was: a task without a scope, a person, another instance, and work for another scope.

## Green

```text
$ cargo xtask verify
Totals: 24 passed, 0 failed (24 items)
verify passed
```

All tests of that run together: 1048 passed, 0 failed, 112 ignored. The slow ones over a vault, which that run leaves out:

```text
$ cargo test -p factkeep-team -- --ignored vault
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 32 filtered out; finished in 42.04s
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 81 filtered out; finished in 37.18s
test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 40 filtered out; finished in 3.15s
test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 49 filtered out; finished in 118.55s
```

## Ways around that were tried

| Way | Now |
| --- | --- |
| A push that names the claim, or leaves it out | Refused |
| The tool `write`, `/v1/store/commit`, and `add`, `set`, `link`, `mv`, `apply` and `artifact put`, on a server and on a file | Refused |
| `factkeep serve --mcp` on a file, where no server checks | Refused |
| Another process on the same store writes for the same instance | Refused |
| An instance that chose no name | Counts as all instances of its agent |
| **A program gives another session with its commit** | Found here. It counted as that other instance. Now the header decides, and the session is only kept as a name |
| **A new session works in the folder of a task and writes a plain fact** | Found here. It counted as another instance, while its `push` did not. Now both count as the one that claimed |
| The claim ends, or is given back, while the write is on its way | The write expects the version of the task, and is refused |
| A page that is written, approved or refused during the claim | The claim is tried again |
| A page with headings, or with line breaks of six other kinds | Each line is quoted |

What still gets past is in `docs/limits.md`: an agent that takes another name or gives its task up, a vault that is changed by hand, and a write that was checked just before another process of the same instance claims.

## At random

Four threads do 250 random steps over four teams, and the store fails now and then. The history is then checked: each write of an agent against the scopes it held, and each claim against the pages of that moment. 400 histories in memory passed.

At first the check failed about once in 40 runs. The agent had held a second task that allowed the write, and the time of that one ran out between the check and the commit, because the clock of this test jumps by minutes. The check now names this case. It came up three times in some 60 runs, and no write got out in another way.

## Speed

One SQLite file with 100,000 finished tasks, on a computer that did other work too. The promise is a claim in less than 100 ms.

| What | Median | 99% under |
| --- | --- | --- |
| Claim without a scope | 10.0 ms | 25 ms |
| Claim with a scope and three pages, each with 50 versions | 4.2 ms | 12 ms |
| Push without a claim, while the agent holds 200 tasks with a scope | 4.8 ms | 9 ms |
| A plain write of an agent without a server | 287 ms | 470 ms |

The last one reads every task, because there is no index to ask. A person does not pay for it.

## Broken on purpose

| Change | Noticed by |
| --- | --- |
| Pages come from the bottom up | `pages_come_from_the_workspace_down` |
| The newest page applies, approved or not | `a_page_has_a_newer_proposal` |
| Scopes are compared as text, so `prices-old` is in `prices` | `a_scope_is_a_key_and_all_below_it` |
| An agent can approve a page | `only_a_page_is_a_page` |
| Pages may move during the claim | the random test |
| A page that nobody can read is passed over | `a_page_that_nobody_can_read` |
| A push with a claim is not checked | `a_push_reaches_outside` |
| A push without a claim is not checked | `an_agent_leaves_out_its_claim` |
| A plain write is not checked | `a_claim_is_given_back_meanwhile` |
| What other processes did is not read first | `a_claim_that_ended` |
| An instance without a name is free | `all_instances_without_a_name_count` |
| A claim whose time is over still binds | `a_claim_that_ended` |
| People are bound too | `a_person_writes_anywhere` |
| A claim may end during a write | At first nobody. Now `a_claim_ends_while_its_agent_writes` |
| A claim without a scope may end during a write | At first nobody. Now the same test |
| New tasks do not get the scope | `work_is_divided` |
| `sys` can be a scope | `a_scope_is_not_for_tasks` |
| The board ignores the scope | `the_board_shows_one_scope` |
| The session in a commit names the program | `a_program_cannot_step_out_under_another_name` |
| Nothing is checked without a server | `an_agent_that_holds_a_task_stays_in_its_scope` |
| A new session in the folder is free | `an_agent_stays_in_the_scope_of_its_task` |
| Other line breaks do not end a line of a page | At first nobody, because they were shown as signs. Now `a_page_cannot_pretend` |
| A page is not quoted | `a_page_cannot_pretend` |
| An old page stays in the folder | `an_agent_reads_its_scope` |
| The file with the pages counts as a stray file | `an_agent_reads_its_scope` |

## Not run

- A real agent. Whether agents follow the pages is not measured.
- Linux and Windows.
- The web app shows no scope yet. It is not part of this change.
