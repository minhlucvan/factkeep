# Factkeep

A fact layer for AI agents, in Rust, over any storage. People and agents both follow this file.

<!-- protected:start -->
## Never

1. Never let one account read or change another account's facts.
2. Never overwrite or delete a stored version. A correction adds one.
3. Never show a fact in a past view before its date in that view: the recorded date for "as of", the public date for "public by". If the public date is unknown, use the recorded date.
4. Never put client names, private numbers or home folder paths in this repository. Examples are invented.
5. Never weaken a check, a scenario or this section to make a change pass. Ask the owner.
6. Never push, publish a package or open a pull request without the owner's word.
<!-- protected:end -->

## Before you call it done

```bash
cargo xtask verify
```

Paste what it printed. If something did not run, say so and why.

## Working on another machine

When `.env` lists a remote machine, run code work there by default: the `remote-dev` skill says
how, and `scripts/remote/remote.py` chooses a reachable machine and syncs through git. The
owner may say to stay local. [Remote development](docs/remote-dev.md).

## Build and task cache

When a machine runs several worktrees or sessions, run heavy checks through the layer cache:

```bash
python3 scripts/cache/cache.py run --task-cache -- cargo xtask verify
```

It keeps a source/tool fingerprint, an opt-in result cache for read-only tasks, and one shared
Cargo target per toolchain (one cargo command at a time). The cache lives outside the repository.
Inspect it with `status` and prune it with `prune` (dry run by default); never use
`--task-cache` for a command that writes to the repository. See
[scripts/cache/README.md](scripts/cache/README.md).

## Changing behaviour

Follow the skill [factkeep-change](.agents/skills/factkeep-change/SKILL.md). In short, and in this order:

1. **Boundary:** which crate owns it.
2. **Contract:** the scenario in a spec, and the type in `crates/contract`.
3. **Failing test:** run it and keep the red output.
4. **Implementation:** the least code that turns it green.
5. **Guard:** a check, if the mistake could come back.

Writing a proposal never starts the implementation. The owner says when to go on.
A fix that changes no promised behaviour needs only a failing test first.

## One home for each fact

| Fact | Home |
| --- | --- |
| Shapes and the store trait | `crates/contract` |
| What the system promises | `knowledge/specs`, written only by `cargo xtask archive` |
| Which crate may use which | `xtask/src/boundaries.rs` |
| Words | [Glossary](knowledge/Glossary.md) |
| Why, and what would reverse it | `knowledge/decisions` |
| Note types and the learning loop | [METHOD](knowledge/METHOD.md) |

Point to the home. Do not copy from it.

## Copy these

| To write | Start from |
| --- | --- |
| A store | `crates/store-memory/src/lib.rs` and its one-line test |
| A pure rule | `crates/core/src/staleness.rs` |
| A behaviour every store must show | `crates/conformance/src/behaviours.rs` |
| A repository check | `xtask/src/boundaries.rs` |

## Rules a check cannot hold

- Add a crate, trait or setting only when a second real use needs it.
- An error says what is wrong and what to do next.
- Mark a shortcut `not a precedent` where it stands, with the reason.
- When someone corrects you, change a check, a tool or a skill step. If you cannot yet, write a lesson.
- Run OpenSpec as `pnpm exec openspec`. The folder `openspec` is a link to `knowledge`.
