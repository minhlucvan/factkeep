# Verification

Part 0 only, on 29 December 2026. Nothing else of this change is built.

## Red

`cargo test -p factkeep-team --test talking`, with the four new tests and the code of before. The memory store and SQLite gave the same:

```text
an_agent_that_may_not_read_the_page ... FAILED
  called `Result::unwrap_err()` on an `Ok` value: SaidInThread { …, questions: [Key("sys/tasks/…/question-1")] }
a_page_that_is_closed_after_the_question ... FAILED
  left: (0, 1, 1)  right: (0, 0, 0)        (held, ready, number of ready)
a_claim_that_is_over_opens_nothing ... FAILED
  left: (0, 1, 1)  right: (0, 0, 0)
a_task_on_a_closed_page ... FAILED
  left: [".../other", ".../count"]  right: [".../other"]
test result: FAILED. 38 passed; 8 failed; 23 ignored
```

What such a claim gave, from a run before:

```text
Some(("Is this right?", [Input { key: Key("shop/launch"), version: Some(Version(1)), … }],
  Some("It is about these words: \"42 shops\"\n\n")))
```

## Green

- `cargo test -p factkeep-team`: 1,658 passed, 0 failed, on the memory store and SQLite
- The four first tests on the vault store: 4 passed. And `a_question_under_a_plain_fact` there: 1 passed
- `cargo clippy -p factkeep-team --all-targets -- -D warnings`, `cargo fmt --all --check` and `cargo xtask check`

On the way `only_a_person_asks` failed, because a page that does not exist was refused with another kind of error than before. The code was changed, and not the test.

**A task that comes in between.** Another program can write a task after `read_task` refreshed the index (its first line, in `team.rs`) and before it reads the store. The index does not know that task then. `claim` by key reads twice, so the second look held it back, and an agent that writes heard nothing. One that may only answer questions got `only_sees` between the two, and so learned that the task exists. The test `a_task_about_a_closed_page_appears_meanwhile` lets the task come before each call to the store in turn. With the old line:

```text
reader, before call 5: Err(OnlySees { agent: Key("agents/reader"), what: "work on a task that is no question" })
test result: FAILED. 0 passed; 1 failed
```

Now `must_see` refuses what the index does not know, and the test passes.

**A question under a plain fact.** The first version of this fix (`46b894cd`) refused it, which was a fault: `a_page_for` looks for the id of a page, and a plain fact has none. Two server tests of the join found it, `manual::each_example_is_taken` and `place::a_question_says_that_its_agent_is_not_there`. They were not run before. The new test `a_question_under_a_plain_fact` failed with that code on both stores:

```text
there is no page `shop/launch/count`: ask under one that you can read
```

Now `ask_page` and `may_be_named` ask `a_fact_for`: a fact that stands takes a question if the nearest page above it is open to the caller. One below a closed page, a page in the trash, the Today of somebody and a key that never was are refused in the same words. Threads, `assign` with a page and moving a task ask for a page as before, and those lines were not changed by this fix. So a thread on a plain fact is refused, as it was. With the wall above left out, the test fails.

**Breaks on purpose.** Each made at least one of the four tests fail: a claim that is over counts again, the inbox without the filter, a claim without the check, and an agent that is not checked in a thread or under a page.

## What each of them sees now

With a page that is closed to them. The first four are tested. The others were read in the code.

| Case | What they see |
| --- | --- |
| A person names an agent or a person who may not read the page | A refusal: "`agents/stock` may not read this page, so they would never see it: name someone who may". It tells the right of somebody else, and only to one who may read the page. For people it said so before. An agent in the thread that names a person learns it too |
| A person who may not read the page asks under it | "there is no page `…`: ask under one that you can read", the same as for a page that does not exist |
| The page was closed after the question: the inbox | Nothing of it, and it is not counted |
| `claim` on it | Without a key, the next task or none. By its key, the same as for a task that does not exist |
| The agent holds the task when its page is closed | Its claim runs on. The inbox lists it below what it holds, `claim` gives it again, and it can answer and hand in. Another program of the same agent hears that it is taken, and until when |
| The claim ended after that | Inbox and `claim` give nothing. **`renew` still gives the task, if nobody else took it,** because it asks only whether this program held it. So a holder can also renew a running claim for ever |
| The person who asked | The question stands in the thread as one that waits. Why, is not said (0.4) |

## Other doors that do not ask

Read on 29 December 2026: each function of `crates/team/src` and `crates/server/src` that reads a task, a comment or a run. None of these asks whether the caller may read the page. They were not tried with a wall.

| Door | What it gives | In |
| --- | --- | --- |
| `store_get`, `store_history`, `store_scan` | everything below `sys/`: tasks, comments, messages, runs, and the pages too | the server |
| `renew` | the whole task, see above | `claiming.rs` |
| `answer`, `give_up` | that the task exists and how it stands. `answer` also gives its line | `claiming.rs` |
| `under`, and `keep`, `make_work`, `close` | questions with their answers. `make_work` and `close` work with any key of a question. The server asks `must_see` before the list, and that says yes to everyone today | `under.rs` |
| `queried`, and the list of plugins | the answer of a tool, and the titles of what was asked | `querying.rs`, `plugins.rs` |
| `outbox` | the lines of what the caller asked for, also if the page was closed since | `team.rs` |
| `waits_for_people`, in the inbox of who may approve | questions and results that wait, of all pages | `team.rs` |
| `runs`, `run`, and what is done with a step | the work with its steps and words | `playbooks.rs`, `following/` |
| `made_by` | which task and which agent made a version | `reviewing.rs` |
| `assign` with a reason that exists | the line of the task that is there already | `asking.rs` |
| the `inputs` of a task | the keys of pages. `sees` does not look at them | `index.rs` |

**So part 0 closes the way that a question takes, and no wall may be set because of it.** The rest is what `keep-one-tree` plans in 5.3 to 5.8: one list of what each place below `sys/` is about, a view before the store, and a test over every route that begins red. These doors ask already, so they are no gap: the lists of tasks and the board, one task, my tasks, the day, the journal, briefs, suggestions, and the threads of a page.

## Not run

- `cargo xtask verify`, and the tests of the server and the command line (`cargo test -p factkeep --test server`)
- The other tests of the team on the vault store
- A real server with a closed page. No server can close one yet

## Whether it can happen today

Before the mending and after it, `with_walls` is called in tests only, in `release/0.2.0` and here, so on a server each page of a space is open to everyone in it. This was read in the code, and not tried on a running server.
