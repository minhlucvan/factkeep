# Verification

## Before: the hook lets a "no" through

Seen on 28 December 2026 with a finished debug program of another worktree, whose `hook.rs` and `settings.rs` are the same as here at `3fa3c04`. The settings were invented, in a folder of their own. The window `win-1` is `agents/writer`, with `email` set to "no" and `Bash` to "asks". Each time the hook got `{"session_id":"win-1","tool_name":"mcp__x__email"}`, and `Bash` in the second line.

```text
== whole, email is no
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"The approved handbook of `agents/writer` sets the tool `email` to no"}} [exit 0]
== whole, Bash asks
{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","permissionDecisionReason":"The approved handbook of `agents/writer` says to ask before the tool `Bash` is used"}} [exit 0]
== settings broken
 [exit 0]
== tools missing for this agent
 [exit 0]
== file gone
 [exit 0]
== file gone, window named by hand
 [exit 0]
== file not readable
 [exit 0]
```

An empty answer lets the tool through. These five are the red run for 1.2.

## 1.1: an agent that is out reads nothing

Ran on the eighth join (`8d0248d5`), 28 December. The first runs, on two older bases, had shown that the interface did not say `out` for every address that can answer it. The table now says it once, for each that needs a login apart from `/v1/me`.

```text
$ cargo xtask openapi && RUST_TEST_THREADS=4 cargo test -p factkeep-server -p factkeep
875 passed, 2 failed, 160 ignored
$ cargo test -p factkeep-contract -p factkeep-core -p factkeep-mcp -p factkeep-team -p factkeep-review -p xtask
1928 passed, 0 failed, 573 ignored
$ cargo clippy (contract, core, mcp, team, server, factkeep) --all-targets -- -D warnings
no warning
```

The two that failed:

- `an_agent_that_is_out_reads_nothing`: a mistake in the program. `factkeep get` said `storage`, "the storage failed", because the client of the server did not know `out`. It now says `forbidden` with the reason of the server, as for everything else that a plain fact is refused for.
- `the_index_finds_what_a_look_at_every_fact_finds`: not from here. It draws facts by chance, and wants more than 20 that cannot be read. With seed 782881697544196433 it drew 18. The next run was green.

```text
$ RUST_TEST_THREADS=4 cargo test -p factkeep-server -p factkeep -p factkeep-store-remote
986 passed, 0 failed, 160 ignored
$ cargo clippy -p factkeep-store-remote -p factkeep-server -p factkeep --all-targets -- -D warnings
no warning
$ cargo xtask check
14 checks ok
```

Then the check was taken out at each of its five places alone:

| Taken out | Red |
| --- | --- |
| At the door | `an_agent_that_is_out_reads_nothing` |
| For the list of spaces and the news | `an_agent_that_is_out_reads_nothing` |
| After the wait for a place | `what_was_open_ends_when_it_is_taken_out` |
| On the open news line | `what_was_open_ends_when_it_is_taken_out` |
| Each second in an open request | nothing at first, so there is a new test for a decision by another program: `whoever_waits_hears_of_it_from_another_program_too`. Without the check it waits for 15 seconds, with it for one |

The decision about an agent and the trash do not touch: its page can go into the trash and out again, and it stays out. Taking back the first decision or a later one lets it read at its next question, in the team and on the server.

Not run: `cargo xtask verify` as a whole, the walks in a browser, and what needs a vault.

### In the ninth join, 2026-12-28

On e9e38f59: `cargo xtask verify` passed, 3,441 tests, 0 failed. All 155 walks passed on a release build.
