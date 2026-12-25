# Factkeep

A fact layer for AI agents. It keeps each fact with its evidence, its history and the exact versions of the facts it rests on, over any storage, so an agent can tell what is still true.

**Status: early.** What works today is the store contract, one in-memory store, the shared tests every store must pass, and the rule that finds stale facts. There is no command line yet. The [roadmap](knowledge/Roadmap.md) says what comes next.

## Work on it

You need [rustup](https://rustup.rs), Node 24 and pnpm 12.

```bash
pnpm install
```

```bash
cargo xtask verify
```

The second command runs every check: format, lint, the repository's own rules, tests and specs. CI runs the same command.

## Find your way

| To learn | Read |
| --- | --- |
| The rules for changing this repository | [AGENTS.md](AGENTS.md) |
| How the parts fit together | [Architecture](knowledge/Architecture.md) |
| What the system promises | [specs](knowledge/specs) |
| Why it is built this way | [the vault index](knowledge/00%20Index.md) |

## Licence

MIT or Apache-2.0, at your choice.
