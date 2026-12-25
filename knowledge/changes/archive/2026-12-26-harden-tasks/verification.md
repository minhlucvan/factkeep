# Verification

## Red

The new shapes and methods existed, and the methods answered nothing useful. `cargo test -p factkeep-team -p factkeep-app -p factkeep-store-sqlite -p factkeep-store-vault --no-fail-fast`:

```text
crates/team/tests/hardened.rs: 4 passed; 40 failed
crates/team/tests/working.rs: 47 passed; 2 failed (the_approved_agent)
crates/app/tests/changing_facts.rs: 26 passed; 1 failed (tasks_are_left_to_the_team)
crates/store-sqlite/tests/file.rs: 19 passed; 1 failed (a_damaged_row_is_named)
crates/store-vault/tests/reading.rs: 17 passed; 1 failed (a_note_that_cannot_be_read_is_named)
```

Two kinds of test never were red, because the code was right before: a push after a person dropped the task, and one after a person answered for it. The tests in `random.rs`, the two new ones in `between.rs` and `many_start_together` were written after the code. They were seen failing when the code was broken on purpose.

Found later by running the reviewer's own tests, with a failing test first: several tasks that an agent finished in one tick of the clock were put in order by name. So the depth began again. They now follow the order of the commits.

## Green

`cargo test -p factkeep-team` passes over memory and SQLite, and all 59 tests that can run over a vault passed there.

- **Random work:** four callers at once over four teams, while the store fails before a commit, after it, or when it is read. They also write past locks, change their agent, and approve and refuse it. Then the whole history is checked: nothing changes after its end, no key is locked twice or written past its lock, each claim has the version that was approved at that commit, and an index that followed shows the same as a new one. 401 runs passed with `--ignored for_longer`, and 24 run each time.
- **The reviewer's own tests** ran on a copy. The two that stop now do so because the request is refused as wanted: a text that is too long, and the eleventh task in a row.

The code was broken on purpose in 45 places, in copies. Tests fail for each:

```text
caught bad fact stays in the index
caught input that cannot be read is ignored
caught claim does not say which input is broken
caught circle over names only: self after full key
caught push looks at no lock
caught write looks at no lock
caught no expectation about the lock
caught write lets work accept
caught write checks no files
caught write lets work decide
caught write lets anyone write tasks
caught write allows a mark beside others
caught push allows a mark beside others
caught third claim goes on
caught a wrong clock holds for a year
caught no room for two clocks
caught a refusal does not end an approval
caught taken back counts as never
caught wrong content stays approved
caught any author can approve an agent
caught approval never looked up again
caught claim does not expect the decision
caught decision needs only work
caught an agent can have any role
caught dropped reason can be followed
caught existing tasks are not named
caught no origin after finishing
caught origin for ever
caught no limit of unfinished tasks
caught long texts pass
caught limit for persons too
caught lists have no limit
caught notes grow
caught count comes last
caught one short answer ends the reading
caught those who waited get old news
caught everyone reads alone
caught decided things still wait
caught an agent sees what waits for a person
caught board ignores who asked
caught names count finished tasks
caught sqlite hides what is damaged
caught app changes tasks
caught ready body hides what is damaged
caught origin asks no task
```

Three of them were missed at first. The tests now write a plain number over a task, forge an approval past the team, and let a person ask for more than 1,000 tasks. The origin of an artifact is checked in two ways, by the commit and by the outputs of the task. Taking away only one is not seen, because the other one holds. Without both, the test fails.

### Speed

`cargo test --release -p factkeep-team --test speed -- --ignored --nocapture`, one SQLite file with 100,000 finished tasks. Other programs kept the computer busy, with a load of 5 to 15, so the version before was measured in turns with this one, twice each. The numbers are medians:

| | before | now |
| --- | --- | --- |
| Claim the oldest task | 3.6 and 5.0 ms | 7.2 and 5.6 ms |
| Push an artifact and finish | 6.2 and 6.7 ms | 8.1 and 5.1 ms |
| Claim after another program wrote | 17 and 14 ms | 17 and 19 ms |
| First page of the board | 13 and 12 ms | 17 and 19 ms |
| First question after a start | 264 and 303 ms | 254 and 375 ms |

500 instances that claim at once over 8 threads needed 5.5 to 6.7 s in all. One waited 42 to 89 ms in the middle, and at most 0.8 s. It made no clear difference whether the team had caught up before, because they share one reading. SQLite writes one commit after the other, and that is most of the time.

## Not run

- Two computers with clocks that differ. The tests only move the clock of one team.
- A store over a network. A store in memory that waits and gives few changes at once stands in for it.
- Linux and Windows.
