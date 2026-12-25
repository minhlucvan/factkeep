# Verification

## Red

`cargo test -p factkeep-team --test hardened --no-fail-fast`, with the new field in place but not used:

```text
a_new_instance_each_time, in memory and in SQLite: left (0, None), right (1, None)
75 passed; 2 failed
```

## Green

`cargo xtask verify` passes. The tests of `hardened.rs` over a vault and 401 long random runs passed too.

The code was broken on purpose in 7 places, one after the other. Tests fail for 6 of them:

```text
caught the instance always counts
caught the instance never counts
caught turned round
caught it counts for ever
caught a claim of a wrong clock hides the others
caught the default is that it chose
not caught an old claim is not taken out
```

The fifth was missed at first and got the test `a_clock_was_days_ahead`. The last one changes no answer: old entries of a task that was claimed again would only stay in memory.

## Not run

- The server with this rule. It says for everyone that they did not choose, until it tells them apart.
- An MCP client without a name for its instance, against a running server.
