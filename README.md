# Factkeep

A fact layer for AI agents. It keeps each fact with its evidence, its history and the exact versions of the facts it rests on, over any storage, so an agent can tell what is still true.

**Status: early.** Version 0.1 is being built and nothing is released yet. You build the program yourself. It has been tested only on macOS.

## Who it is for

Use it if AI agents write notes, reports or numbers for you, and you need to know which of them are still true. A price is copied into five pages, then the price changes. Factkeep tells you which facts were built on the old price.

You use it from the command line. Your agents use it from there too, or through its [MCP server](docs/for-agents.md#mcp-server). The facts live in one of two places that you choose:

- **A vault:** a folder of Markdown notes in a Git repository. People can read and edit the notes as before.
- **SQLite:** one file. It needs nothing else.

## Try it

You need [Rust](https://rustup.rs). Open a terminal in a copy of this repository and build the program. This took half a minute on our computer. The first time, it also downloads what it needs.

```sh
cargo install --path crates/cli --locked
```

Now go to an empty folder. Make a store, and add a price with the exact words that prove it. Then add a yearly cost that rests on this price.

```sh
factkeep init --store sqlite://facts.db
factkeep add price/hosting --value 20 --kind extracted --status supported --source https://hosting.example/prices --quote '$20 a month'
factkeep add cost/hosting-year --value 240 --kind derived --status supported --rests-on price/hosting
factkeep check
```

```text
made .../facts.db
made .../.factkeep.toml
price/hosting  version 1  written
cost/hosting-year  version 1  written
nothing needs attention
```

Three dots stand for something that is different on your computer. Now the price goes up. You read version 1 of it, so you say `--saw 1`.

```sh
factkeep set price/hosting --saw 1 --value 25 --source https://hosting.example/prices --quote '$25 a month'
```

```text
price/hosting  version 2  written
```

Ask what needs attention. The command ends with exit code 1, because it found something.

<!-- ends with 1 -->
```sh
factkeep check
```

```text
cost/hosting-year  stale, because of price/hosting
1 facts need attention, and 0 problems in notes
```

The yearly cost was built on the old price. Factkeep does not correct it. It tells you, and it shows why:

```sh
factkeep explain cost/hosting-year
```

```text
cost/hosting-year  version 1, supported, derived
  value     240
  rests on  price/hosting@1
  recorded  2026-12-25T15:39:47.574Z
  attention stale, because of price/hosting

Rests on:
  price/hosting@1  20  (now at version 2)
    source: https://hosting.example/prices, "$20 a month"
```

Work the cost out again, and say what it rests on now:

```sh
factkeep set cost/hosting-year --saw 1 --value 300 --rests-on price/hosting
factkeep check
```

```text
cost/hosting-year  version 2  written
nothing needs attention
```

The old versions are still there. `factkeep history cost/hosting-year` shows them.

## What to read next

| To do this | Read |
| --- | --- |
| Start a project of your own, in a vault or in SQLite | [Start](docs/start.md) |
| Use a folder of Markdown notes that you already have | [Existing notes](docs/existing-notes.md) |
| Start a wiki for a team from a folder that works | [Team wiki](kits/team-wiki/README.md) |
| Look up a command, a date rule or an error code | [Commands](docs/commands.md) |
| Read what agents made, and approve or refuse it | [Review](docs/review.md) |
| Let an AI agent use it | [For agents](docs/for-agents.md) |
| Run a server for a team | [A server for a team](docs/server.md) |
| Give tasks to several agents, and accept what they make | [A team of agents](docs/agent-team.md) |
| Know what does not work or was not tested | [Limits](docs/limits.md) |

## What it does not do yet

- There is no download and no package. You build it from this repository.
- It has no accounts. Anyone who can read the store can read every fact in it. Use one store for each customer.
- It keeps a source and its quote, but it does not open the source to compare them.
- It does not change a stale fact by itself, and it never calls an AI model.

[Limits](docs/limits.md) has the full list. The [roadmap](knowledge/Roadmap.md) says what comes next.

## Work on it

You need [rustup](https://rustup.rs), Node 24 and pnpm 12.

```sh
pnpm install
```

```sh
cargo xtask verify
```

The second command runs every check: format, lint, the repository's own rules, tests and specs. CI runs the same command.

| To learn | Read |
| --- | --- |
| The rules for changing this repository | [AGENTS.md](AGENTS.md) |
| How the parts fit together | [Architecture](knowledge/Architecture.md) |
| What the system promises | [specs](knowledge/specs) |
| Why it is built this way | [the vault index](knowledge/00%20Index.md) |

## Licence

MIT or Apache-2.0, at your choice.
