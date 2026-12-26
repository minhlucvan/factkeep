# Verification

## Red

`cargo test -p factkeep-team --test hardened --no-fail-fast`:

```text
a_new_instance_each_time and a_push_without_a_claim, in memory and in SQLite:
"tasks have asked for each other 10 deep: a person must decide whether this goes on. Ask one with a question about your task"
77 passed; 4 failed
```

The push already counted by name. Only the way out was missing in the text.

## Green

`cargo xtask verify` passes. The two tests over a vault passed too.

The code was broken on purpose in 4 places, one after the other. Tests fail for each:

```text
caught a push without a claim starts at depth 0
caught the way out is never named
caught the way out is named to one with a chosen name
caught the way out is named to one that names its claim
```

## Not run

- A running server with this text. It says for everyone that they did not choose, until it tells them apart.
