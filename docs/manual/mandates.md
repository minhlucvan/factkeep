# mandates

Hand in a rule by which changes count at once.

A **mandate** says which changes count without a yes for each: where, from whom, after which checks, and until which day. Only a person says yes to a mandate. You can write one and hand it in.

You need the command line for it. A mandate is a folder with files, and `push` over MCP sends only single pages. If you have no command line, end the task with `hold` and `give_up`, and say so.

## Write it

Make a folder in `scratch/`, such as `scratch/tea-prices`, with two files:

- `mandate.toml` decides
- `README.md` says why, in words. It decides nothing, and its first heading is the title

```toml
covers = { scope = "shop/market", from = ["agents/reader"] }
until = 2026-06-30

[[check]]
rule = "moves-at-most"
percent = 20
```

`until` is the last day: put one that is still to come, at most a year away. `factkeep mandate suggest --help` names every property and check.

## Hand it in

1. `factkeep mandate try scratch/tea-prices` says what it would have done in the last 30 days. It writes nothing.
2. `factkeep mandate suggest scratch/tea-prices` hands it in. It then stands at `mandates/tea-prices` and waits for a person. In the folder of a task, it is the result of that task.
3. `factkeep push --done` ends the task.

To change one that is there, add `--saw` with the version that you read. The approved one goes on until a person says yes to yours.

## Mistakes

- **You cover more than the person said.** Take their words, the smallest place and the closest checks.
- **The name is taken.** You get `name_taken`, also if the other one still waits. `taken` names it and its version. Take another name, or read that one and change it with `--saw`.
- **You write the folder outside of `scratch/`.** Then `push` takes it for a result that you forgot.
- **You promise something in `README.md`.** Only `mandate.toml` counts.
- **You add scripts.** This version runs none, and refuses the folder.
