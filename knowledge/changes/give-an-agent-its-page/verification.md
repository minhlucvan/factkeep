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

## 1.1: ran, with one gap that is fixed and not run yet

On the base `acddd78e` with the suggestions, 28 December. With the check taken out everywhere, `what_was_open_ends_when_it_is_taken_out` is red because a request in two parts still reads the page. `an_agent_that_is_out_reads_nothing` was red too, but only because its own logins were wrong, so that run proves nothing for it.

With the check in:

```text
$ RUST_TEST_THREADS=4 cargo test -p factkeep-server -p factkeep
826 passed, 1 failed, 108 ignored
$ cargo test -p factkeep-contract -p factkeep-core -p factkeep-mcp -p factkeep-team -p factkeep-review -p xtask
1586 passed, 0 failed, 439 ignored
```

The one that failed is `an_agent_that_is_out_reads_nothing`: the server refused with `out`, but the interface did not say so for `GET /v1/files/{sha}`. The table now says it once, for each address that needs a login apart from `/v1/me`. That a person takes the decision back is tried too, in the team (green) and on the server (not reached yet).

Then the sixth join (`d2f61597`) came in, with the undo of the first decision about an agent. Both tests take back the first decision and a later one, and the agent has to read again at the next question.

```text
$ cargo test -p factkeep-team --test members --test fixed
36 passed, 0 failed, 18 ignored
$ cargo check -p factkeep-server
no warning
$ cargo xtask check
14 checks ok
```

Not run since that fix, because it needs a large build:

1. `cargo xtask openapi`: `docs/openapi.json` does not have the new codes yet.
2. The server tests and clippy.
3. The check taken out at each of its five places alone: at the door, for the list of spaces and the news, in open requests, after the wait for a place, and on the open news line.
