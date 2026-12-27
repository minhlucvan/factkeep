# Measure every step

## Why

The new architecture is built in steps. Without the same measurement before and after each one, nobody can say whether a step made the program faster, slower or neither. And agents did worse with our server than with a shared Git folder, twice. A third test makes sense only after the product really changed, and only with rules that the owner has seen.

## What Changes

**Part 1, speed.** One command with invented data that anybody can repeat:

```bash
python3 evals/speed/speed.py run --bin target/release/factkeep
```

- A short run of about a minute, and a long one that is started by hand.
- It shows how busy the computer was, and how late the measuring program itself was.
- `compare` measures two builds in turns on the same computer. It says "slower", "faster" or "no difference shown".
- It finds out why a few tables took 0.2 to 0.7 seconds.

**Part 2, agents against a shared folder.** First three changes to the product, for the faults that cost most in the second test:

- A task can name the results that it must give, and in which form. `TASK.md` shows both, side by side.
- `push --done` refuses if a named result is missing, and says where it belongs.
- Pulling a held task again with `--minutes` changes the time of the claim, and uses up no try.

Then two repairs of the harness, a rehearsal without a model, and the test. **No paid run starts before the owner has read the rules and the cost in [design.md](design.md) and said yes.**

## Capabilities

- Modified: `agent-workspace`
- None for the speed command. It is a tool for us and promises users nothing. Its own `selftest` proves it.

## Impact

- `evals/speed` (new) and `evals/swarm`: Python without packages, owned by the checker
- Crates: `team` and `cli` for the three changes, then `mcp` and `server`, which pass the new field on. No new import rule. **Somebody else than the checker builds them.**

## Not in this change

- A limit in CI that fails when something is slower. Shared computers are too noisy for it.
- Making anything faster. A cause that is found goes to the plan that owns it, such as `save-the-index`.
- Changing the results of the first two tests. They stand.
