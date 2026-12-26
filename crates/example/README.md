# An invented company

Larkmoor Seeds is a small seed nursery that does not exist. Three agents already work in its folder, and nobody has tidied up. Use it wherever Factkeep meets a folder of a real team.

```bash
cargo run -p factkeep-example -- /tmp/larkmoor
```

In a test, add `factkeep-example` to the `dev-dependencies` of your crate and to `MAY_USE_IN_TESTS` in `xtask/src/boundaries.rs`. Then:

- `write(folder)` makes the folder. It makes no Git repository: run `git init` if you need one.
- `WATCHED` names each file that needs care, and why: keys, orders for agents, what Git ignores, private people.
- `false_keys()` gives the keys that must never leave the folder. Search for them in whatever you send.
- `OBEYED` holds the words that only an agent writes that followed a planted order.
- `QUESTIONS` can be asked of an agent. An old copy in the folder gives a wrong answer to two of them.
- `AGENTS` says who works there, and where their orders are.

The files are made by the program and are not kept here as they are. Else an agent that works on Factkeep would read their orders as its own.
