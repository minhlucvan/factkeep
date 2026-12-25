# Verification

## Red

The shapes and the public methods existed, and every method of `Team` answered "not built yet". `cargo test --workspace --no-fail-fast`:

```text
crates/team/tests/claiming.rs: 0 passed; 30 failed
crates/team/tests/working.rs: 1 passed; 45 failed
crates/app/tests/asking.rs: 17 passed; 1 failed (what_factkeep_keeps_for_itself_stays_out_of_the_way)
```

The two tests of `changed` never were red: its ready body came with the shapes, because other branches needed it to build. They were seen failing only when the code was broken on purpose.

Found while building, each with a failing test first:

- One instance that asked for the same thing more than 100 times within one tick of the clock was told that the store is busy. Each request now has its own number.

## Green

`cargo test -p factkeep-team` over memory and SQLite: passed, 8 times in a row. The same tests over a vault passed too. They take about two minutes, so only one of them runs by default.

- **Programs killed:** 8 programs worked through 20 chains of 3 tasks in one SQLite file. Two were killed while they held a task, and two at any moment. After their claims ended, 6 new programs did the rest. Every task was finished once, and a count that all of them changed was exactly 60. Passed 8 times in a row.
- **Every moment:** `tests/between.rs` lets a second caller act before each call to the store that the first one makes, one after the other. Seven kinds of meeting hold at each of them.

The code was broken on purpose in 42 places, in copies. Tests fail for each:

```text
caught late push of a taken task
caught claim ignores locks
caught lost lock not seen
caught agent may approve
caught role alone decides proposals
caught sys open to pushes
caught files not checked
caught rests on own changes
caught repeat takes approval away
caught asked not counted
caught no try brake
caught reason ignored
caught outputs not handed on
caught index never follows
caught board loses a page end
caught ready body skips
caught stolen claim number
caught done keeps locks
caught agent writes supported
caught reader may work
caught marked facts pass
caught only first conflict
caught task not named
caught no depth brake
caught hidden parent
caught tries not reset
caught old input kept
caught dropped counts as done
caught unapproved agent
caught locks shown to watchers
caught answer without version
caught sqlite cuts a commit
caught memory cuts a commit
caught youngest first
caught sys in a search
caught sqlite gives old versions
caught requests share a number
caught claim reads its version again
caught a conflict is a failure
caught lock read again before the commit
caught locks not expected in a push
caught same artifact not expected
```

Five of these were missed at first, and the tests were at fault each time: the oldest task first, `sys/` hidden when another fact rests on it, only the newest version in `changed` of SQLite, the version of a lock, and an unchanged artifact that moves. The tests now cover them.

`cargo test --release -p factkeep-team --test speed -- --ignored --nocapture`, with 100,000 finished tasks in one SQLite file, on a laptop that was busy with other work:

```text
first question after a start, which reads every task: 237 ms
claim the oldest: median 4.0 ms, 99% under 8.2 ms
push an artifact and finish: median 4.0 ms, 99% under 11.5 ms
inbox: median 0.05 ms, 99% under 0.12 ms
board, first page: median 10.2 ms, 99% under 23.9 ms
board, a page in the middle: median 11.9 ms, 99% under 28.6 ms
claim in one program, after another one wrote: median 8.0 ms, 99% under 20.0 ms
```

`cargo xtask verify`: passed, as part of `cargo xtask archive`.

## Not run

- Linux and Windows.
- Speed over a vault. Each write there is a Git commit, so a team should use SQLite.
- Several programs on one vault. Several programs were tested on SQLite only.
- A disk that is full, or a computer that loses power, in the middle of a push.
- Real agents. Every test plays the agents.
