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

## 1.2: the hook asks if it cannot know

Four new tests in `crates/cli/tests/server/hooks.rs`. On 28 December 2026 they ran first against the sources of the command line at e631409f, without this step:

```text
$ cargo test -p factkeep --test server --no-fail-fast -- hooks::
test hooks::a_cleared_window_with_damaged_settings_is_held ... FAILED
test hooks::a_window_with_a_name_is_held_too ... FAILED
test hooks::an_agent_whose_tools_cannot_be_read_does_not_start ... FAILED
test hooks::damaged_settings_free_no_tool ... FAILED
assertion `left == right` failed: a mistake: mcp__email__send:
  left: ""
 right: "deny"
test result: FAILED. 8 passed; 4 failed; 0 ignored; 0 measured; 772 filtered out
```

With this step:

```text
$ cargo test -p factkeep --no-fail-fast
756 passed, 1 failed, 167 ignored
$ cargo test -p factkeep --test server --no-fail-fast -- hooks::
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 772 filtered out
$ cargo clippy -p factkeep --all-targets -- -D warnings
    Finished
```

The one that failed was `a_window_with_a_name_is_held_too`, by a mistake in the test: it logged in an agent whose handbook nobody had approved, and the server refuses that. It now logs in an approved one with a "no". The second line ran after that, and the other 756 did not run again, because only this test had changed.

Twelve breaks on purpose, one at a time, each against the tests of the hook. Each made at least one test fail:

- The mark is not looked at, a damaged mark counts as none, or `factkeep start` keeps no list in it
- A remembered "no" is only asked, or what is not known is silent
- The name of the window is not looked at, or a store of one's own is asked about
- After `/clear`, the old window goes without its mark, or the new one gets none first
- An `agent.toml` that cannot be read counts as empty
- `login --as` keeps no list, or does not say that it has none

Not run for this step: `cargo xtask verify` as a whole, the walks in a browser, Windows, and the hook inside a real window of Claude Code.

**What changed in the plan.** The scenario said that the person is asked about a "no" too. Now the window remembers its "no" itself and refuses it, also with damaged settings. Everything else is asked. `login --as` keeps the list of tools as well, or an agent that only logged in would be asked about each tool. If that list cannot be read, the login holds and says what the hook does until the next start.

**Left out, and what happens then:**

| Case | What the hook does |
| --- | --- |
| The mark and the settings are both gone | Silent: nothing on the computer knows that the window is an agent. `docs/limits.md` says that the hook is no wall |
| A window that was an agent before this version, and did not start again, with damaged settings | Silent: it has no mark |
| `/clear` while the settings are damaged | Asks about everything, also a "no": the list does not go along |
| `/clear` on Windows, or with a damaged `cleared.json` | Silent until the agent is started again |
| The session has a name with other signs than letters, digits and `-`, or more than 100 | Has no mark, so damaged settings make it silent |
| More than 1,000 newer sessions on one server | The window is forgotten together with its mark, so it is silent |
| Claude Code sends something that is no JSON | Silent, unless `FACTKEEP_AGENT` is set |
| `FACTKEEP_AGENT` and `FACTKEEP_KEY` are set, and nobody logged the agent in here | Asks about everything, and `factkeep start agent` cannot help without a login of the person |
| A helper that names itself for each command | Is held to the list of the window, not to its own |
| A "no" that was approved after the start | Not known before the next start: that is task 3.3 |
| Claude Code runs in `bypassPermissions`, or without a person | Nobody tried what "ask" does there |

## Stage 2 — one click (C4 + C6), the read of the one page

Through [one-agent-page-one-click-setup](../archive/2027-01-02-one-agent-page-one-click-setup/proposal.md). WS-A added `builtin`, `desktop` and `start` to `GET /v1/agent/setup` and kept every existing field.

### Red

First run of `cargo test -p factkeep --test server one_click::`: `admin_is_builtin_before_its_yes_and_the_click_is_the_yes` read `builtin: null` (left `(false, null)`, right `(false, false)`), and `a_window_agent_is_not_builtin` the same. `desktop` and `start` were absent. After the fields were added, the admin read first said not Built-in because the seed folder is approved at version 1; the rule was corrected to "admin's `agent.toml` is still the seed's", and the test learned that the seed is approved at 1 and the first click writes version 2.

### Green

- `one_click::admin_is_builtin_before_its_yes_and_the_click_is_the_yes`: fresh admin reads `runs:false, builtin:true, approved:1, version:1`, handbook is the one the click covers, `beside:[]`, `desktop:false`, `start:null`; after `agent.begin` it reads version 2, approved 2, `runs:true, builtin:true`, and the round is approved and begun.
- `one_click::a_window_agent_is_not_builtin`: admin after `agent.window` and a new window agent read `builtin:false`.
- `crates/server/src/desktop.rs`: presence for ten seconds, per space; `one_click::...`: queued, preparing, failed with the plain sentence, none.
- 13 of 13 in `one_click::` pass; 3 of 3 in `desktop::` pass. `pnpm exec openspec validate give-an-agent-its-page --strict` is valid.

### Not run

- `cargo xtask verify` as a whole (the lead runs it at the end), and the browser walks.
