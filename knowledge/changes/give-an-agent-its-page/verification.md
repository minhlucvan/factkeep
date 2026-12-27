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

## 1.1: written, and not run yet

The check and its tests in `crates/cli/tests/server/out.rs` are written and were never compiled, because no build was free. The runs, red and green, come with the slot. For the red one the check is taken out at each place alone: at the door, for the list of spaces and the news, in open requests, after the wait for a place, and on the open news line.

`docs/openapi.json` must be made again, because two routes can answer `out` now.
