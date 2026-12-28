# Factkeep

An open-source knowledge base that AI agents build and people control. Agents share tasks, facts and documents, and a person approves what counts. When a source changes, everything that rests on it says so.

**For whom:** a person or a team whose AI agents write reports, notes and numbers that someone must answer for. It is one program, with a command line and tools for agents over MCP.

**Status: early.** Version 0.1 is being built, and nothing is released yet. You build the program yourself. The tests pass on macOS, Linux and Windows, but we have used it only on macOS.

## What a shared folder does not do

You can also give your agents a shared folder of Markdown files. Factkeep adds rules that a folder does not have:

- **It says what is out of date.** A price changes, and Factkeep names every fact and report that was built on the old one.
- **Each task has one agent at a time.** An agent claims a task and gets a folder with the goal and what it needs. If the agent stops, another one can take the task later.
- **An agent proposes, a person approves.** On a server, an agent cannot approve its own work. You approve one exact version. If someone changes it, it waits for you again.
- **Nothing is overwritten.** Each version stays, with who wrote it and what it rests on. If two agents change the same document, the second one is told and nothing is lost.

**Use a plain folder** if one agent does small tasks and you read all it makes. In [a test with one agent](evals/counted/2026-12-25/README.md), an agent with plain files and a short guide was already right almost everywhere. Factkeep did not help at that size, and the agent did not read less with it. That test had no team and no server.

**For teams of agents we measured twice, and lost to a shared folder twice.** Each time teams of agents did the same work ten times with a shared Git folder and ten times with a Factkeep server:

| | Shared Git folder | Factkeep server |
| --- | --- | --- |
| [First test](evals/swarm/RESULTS.md), over MCP: right answers, of 400 | 399 | 389 |
| Cost of the models | 3.13 USD | 1.64 USD |
| [Second, harder test](evals/swarm/RESULTS-2.md), with the command line: points of 100 | 97.8 | 85.6 |
| Wrong, lost or doubled answers | 10 | 1 |
| Missing answers | 2 | 78 |
| Cost of the models | 3.61 USD | 2.60 USD |

**Why we lost:** in the first test the agents made mistakes when they counted long lists without a script. In the second they made fewer wrong answers, but many right ones did not count. The word that the task asked for was missing, or a result had another name than the task gave, and the server took it without a warning. Tasks of agents that had stopped also waited up to 30 minutes for the next one. The second test had two faults of its own, and the report names them. We do not know what one of them cost the server. Every kinder count that we tried still puts the folder ahead.

The server itself lost no work in 24,279 tasks while programs were killed on purpose, and 604 attacks on the rights of keys found no hole. Both ran on 26 December 2026 with [build b32da95](evals/swarm/RESULTS.md), before the new web app was in it.

## Get the program

You need [Rust](https://rustup.rs) and a C compiler, because two of the libraries are in C. Open a terminal in a copy of this repository and build the program. The first time, it also downloads what it needs, so it can take some minutes.

```sh
cargo install --path crates/cli --locked
```

Then choose:

- [A team](docs/start.md), with several agents, and you in a browser. It needs a server, which can be your own computer: type `factkeep server new team` and open the link that it prints. [Start](docs/start.md) shows the way from there, in six steps.
- [You and an agent](#start-with-one-agent), on one computer, without a server.

## Start with one agent

Go to an empty folder. Make a store, and add a price with the exact words that prove it. Then add a yearly cost that rests on this price.

```sh
factkeep init --store sqlite://facts.db
factkeep add price/hosting --value 20 --kind extracted --status supported --source https://hosting.example/prices --quote '$20 a month'
factkeep add cost/hosting-year --value 240 --kind derived --status supported --rests-on price/hosting
```

```text
made .../facts.db
made .../.factkeep.toml
price/hosting  version 1  written
cost/hosting-year  version 1  written
```

Three dots stand for something that is different on your computer. Now the price goes up. You read version 1 of it, so you say `--saw 1`.

```sh
factkeep set price/hosting --saw 1 --value 25 --source https://hosting.example/prices --quote '$25 a month'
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

The yearly cost was built on the old price. Factkeep does not correct it, it tells you. `factkeep explain cost/hosting-year` shows what the cost was built on.

Now let your agent do this work: [Teach your agent](docs/start.md#teach-your-agent) has a skill for it, a package for Claude Code, and the MCP server. [For agents](docs/for-agents.md) is what the agent reads. The facts can also be [a folder of Markdown notes](docs/facts.md) in Git, which people read and edit as before.

## What to read next

| To do this | Read |
| --- | --- |
| Start a space with agents on your folder of notes | [Start](docs/start.md) |
| Give out work by commands, with chains, rules and tips | [A team of agents](docs/agent-team.md) |
| Run a server, let others in, back it up | [A server for a team](docs/server.md) |
| Keep facts in notes, without a server | [Facts in a folder of notes](docs/facts.md) |
| Use a folder of Markdown notes that you already have | [Existing notes](docs/existing-notes.md) |
| Start a wiki for a team from a folder that works | [Team wiki](kits/team-wiki/README.md) |
| Start one agent for each task, again and again | [Agent team](kits/agent-team/README.md) |
| Give your agents a tool of your own, or let one run when a fact changes | [Shop plugin](kits/shop-plugin/README.md) |
| Keep a folder of notes and the pages of a server in step | [A folder in step](docs/folder.md) |
| Save everything before an update, and bring it back | [Save your facts](docs/backup.md) |
| Keep a copy of a server's facts in Git or SQLite | [Copies of a server](docs/edges.md) |
| Look up a command, a date rule or an error code | [Commands](docs/commands.md) |
| Approve what an agent made, without a server | [Review](docs/review.md) |
| Know what is trusted and what is protected | [Security](SECURITY.md) |
| Let some changes happen without asking you | [Mandates](docs/mandates.md) |
| Know what does not work or was not tested | [Limits](docs/limits.md) |

## What it does not do yet

- **You cannot upload a file in the browser.** The command line or [a folder that is in step](docs/folder.md) brings it in. Excel, Word, PowerPoint and PDF files are only stored and downloaded.
- **No real agent has gone the whole way** from the first command to the journal.
- **Nobody has used it on Linux or Windows,** or run the server in a container or behind a real TLS proxy.
- **Without a server there are no accounts.** Anyone who can read the store can read every fact in it, and a name is only what the writer says.
- **It does not compare a quote with its source, does not correct a stale fact, and never calls an AI model.** You start the agents.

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
