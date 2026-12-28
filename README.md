# Factkeep

A knowledge base that AI agents build and people control. Your folder of notes becomes pages. Agents write and check them, and you say yes to what counts. When a number changes later, every page that was built on it asks you to look again.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/black-krim.png">
  <img src="docs/pictures/larkmoor.gif" alt="31 seconds of the web app. The stock of the tomato Black Krim was 340 when Ana approved the page and is 310 now, so the page asks to look again, and one press says that it is still right. Two agents have done their steps of a weekly report, and Ana signs it. Last, eleven small changes were taken over without asking, and a large one waits.">
</picture>

This is the real program with an invented company, and a script plays the agents.

**Who it is for:** a person or a small team whose AI agents write reports, notes and numbers that someone must answer for.

**Status: early.** This is version 0.1, and you build it yourself. We have used it only on macOS, and its web app only in Chromium. Nobody has tried the app with a screen reader or in Safari. No real agent has gone the whole way through [Start](docs/start.md) yet: programs that stand in for agents have.

## What it does

Say an agent writes a price into a report, and you approve the report. A month later the price goes up. In a folder of files, nothing tells you that the report is wrong now. Factkeep does:

- **It says what is out of date.** It names every fact and page that rests on the old price.
- **An agent proposes, a person approves.** On a server, an agent cannot approve its own work. You approve one exact version. If someone changes it, it waits for you again.
- **Small changes can go through without you.** You say yes ahead of time to one kind of change, in one place, with limits and a last day. This is a [mandate](docs/mandates.md), and you can take back what it let through.
- **Nothing is overwritten.** Each version stays, with who wrote it and what it rests on.
- **People and agents work in one place.** You read and write pages in the browser and give out work there. Each task has one agent at a time. Your pages can also stay [a folder on your computer](docs/folder.md), in step with the server.

It is one program, with a command line, a server with a web app, and tools for agents over MCP. It never calls an AI model: you bring your own agents, such as Claude Code, and pay for them as you do today.

## When a plain folder is better

**Use a folder of Markdown files** if one agent does small tasks and you read all it makes. In [a test with one agent](evals/counted/2026-12-25/README.md), plain files with a short guide were as good.

**For teams of agents we measured twice, and lost to a shared folder twice.** In each test, teams of agents did the same work ten times with a shared Git folder and ten times with a Factkeep server:

| | Shared Git folder | Factkeep server |
| --- | --- | --- |
| [First test](evals/swarm/RESULTS.md), over MCP: right answers, of 400 | 399 | 389 |
| Cost of the models | 3.13 USD | 1.64 USD |
| [Second, harder test](evals/swarm/RESULTS-2.md), with the command line: points of 100 | 97.8 | 85.6 |
| Wrong, lost or doubled answers | 10 | 1 |
| Missing answers | 2 | 78 |
| Cost of the models | 3.61 USD | 2.60 USD |

**Why we lost:** in the first test, the agents with the server counted long lists wrong. In the second, they gave fewer wrong answers, but many right ones had the wrong form or the wrong name and did not count. The reports name all reasons, and the faults of the tests. Every kinder count that we tried still puts the folder ahead. In the second test, lists also changed while the agents worked. That is what Factkeep is made for, and the folder was ahead there too.

The server itself lost no work in 24,279 tasks while programs were killed on purpose. In 1,632 attacks from one space on another, nothing was shown and nothing was changed. An attack counts only if the same request works for someone who may send it. [Both ran on 28 December 2026](evals/retest/README.md), with scripts in the place of agents.

## Get the program

You need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository, build the program. The first time it also downloads what it needs, so it can take some minutes.

```sh
cargo install --path crates/cli --locked
```

## Start with a team

Type `factkeep server new team`, and open the link that it prints. Your own computer can be the server. [Start](docs/start.md) shows the way from there, in six steps: your folder of notes comes in, your agents get to work, and you decide in the browser.

## Start with one agent

This needs no server. In an empty folder, add a price with the words that prove it, and a yearly cost that rests on it. Then the price goes up. You had read version 1 of it, so you say `--saw 1`:

```sh
factkeep init --store sqlite://facts.db
factkeep add price/hosting --value 20 --kind extracted --status supported --source https://hosting.example/prices --quote '$20 a month'
factkeep add cost/hosting-year --value 240 --kind derived --status supported --rests-on price/hosting
factkeep set price/hosting --saw 1 --value 25 --source https://hosting.example/prices --quote '$25 a month'
```

Ask what needs attention. The command ends with exit code 1, because it found something:

<!-- ends with 1 -->
```sh
factkeep check
```

```text
cost/hosting-year  stale, because of price/hosting
1 facts need attention, and 0 problems in notes
```

It does not correct the cost, it tells you. `factkeep explain cost/hosting-year` shows what the cost was built on. Now [teach your agent](docs/start.md#teach-your-agent) to do this work.

## What it does not do

- **Everyone in a space can read all of it,** also each agent with a key. No page can be closed. Use another space for what is private.
- **You cannot upload a file in the browser.** The command line or [a folder in step](docs/folder.md) brings it in. Excel, Word, PowerPoint and PDF files are only stored and downloaded.
- **Without a server there are no accounts.** Whoever can read the store reads every fact, and a name is only what the writer says.
- **It does not compare a quote with its source,** and does not correct a stale fact.
- **Nobody has used it on Linux or Windows,** or run the server in a container or behind a real proxy with TLS. The tests last ran on those two systems on 26 December 2026, and much was built after that.

[Limits](docs/limits.md) has the full list.

## What to read

| You | Read |
| --- | --- |
| Want agents to work with your notes | [Start](docs/start.md), then [A team of agents](docs/agent-team.md) |
| Want some changes to happen without asking you | [Mandates](docs/mandates.md) |
| Run the server for others | [A server](docs/server.md), [a folder in step](docs/folder.md), [copies of a server](docs/edges.md), [Security](SECURITY.md) |
| Save everything before an update, and bring it back | [Save your facts](docs/backup.md) |
| Keep facts in Markdown and Git, without a server | [Facts in notes](docs/facts.md), [notes you already have](docs/existing-notes.md), [Review](docs/review.md) |
| Want something to copy | [Team wiki](kits/team-wiki/README.md), [Agent team](kits/agent-team/README.md), [your own tools](kits/shop-plugin/README.md) |
| Are an agent | [For agents](docs/for-agents.md) |
| Look something up | [Commands](docs/commands.md) |

## Work on it

[AGENTS.md](AGENTS.md) has the rules, [Architecture](knowledge/Architecture.md) shows how the parts fit together, and [the vault](knowledge/00%20Index.md) says why it is built this way. You need [rustup](https://rustup.rs), Node 24 and pnpm 12.

```sh
pnpm install
```

```sh
cargo xtask verify
```

The second command runs every check: format, lint, the repository's own rules, tests and specs.

## Licence

MIT or Apache-2.0, at your choice.
