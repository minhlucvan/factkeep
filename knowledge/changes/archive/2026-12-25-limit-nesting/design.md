# Design

## Context

Stores share no code for refusing a commit. Each checks its writes in its own loop.

## Goals / Non-Goals

**Goals:** the same refusal everywhere, before anything is written.

**Non-Goals:** a limit on size. No store has needed one yet.

## Decisions

- **64 levels.** `serde_json` reads 127, and a fact, a commit file or another format wrapped around the value uses some of them. Real tables and lists stay below ten.
- **The rule lives in the contract**, as `Write::check`, so a store cannot choose its own number. The shared suite fails a store that forgets to call it.
- **`float_roundtrip` is set once, in the root `Cargo.toml`.** Setting it in one crate turned it on for its neighbours in the same build, which would hide the fault in a store used alone.
- **SQLite no longer reads each fact back before writing.** With both rules in place, no fact can fail that comparison. Its spec and tests for both stay: they still hold, now through the shared rule.

## Risks / Trade-offs

- A program that uses only the contract and its own JSON reader can still round fractions. Its store must pass the shared suite, which would show it.
