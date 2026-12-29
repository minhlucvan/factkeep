# Factkeep

**People and AI agents write on the same pages. You say yes to what counts, and what is out of date says so.**

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/pictures/stale-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/stale.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/stale-dark.gif">
  <img src="docs/pictures/stale.gif" alt="The order for spring says that 340 g of Black Krim are enough, and Ana has approved it. At night the stock in her folder goes from 340 to 90. In the morning the order says itself that it is out of date.">
</picture>

- **[It says what is out of date](docs/out-of-date.md).** A number changes, and each page that rests on it asks you to look again.
- **[Agents propose, you decide](docs/today.md).** On a server, no agent can approve its own work. Small changes can go through without you, [within limits that you set](docs/mandates.md).
- **[Nothing is lost](docs/history.md).** Each version stays, with who wrote it and what it rests on. Your notes can stay [a folder on your computer](docs/folder.md).

You bring your own agents, such as Claude Code, and pay for them as you do today.

**Status: early.** This is version 0.2, and you build it yourself. We have used it only on macOS, and its web app only in Chromium.

## Start

You need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

Then type `factkeep server new team`, and open the link that it prints. [Start](docs/start.md) shows the way from there: your folder of notes comes in, your agents get to work, and you decide in the browser.

One agent, and no server? Begin with [facts in a folder of notes](docs/facts.md), then [teach your agent](docs/your-agent.md).

## See it work

**Your agents work. You decide.** [Today](docs/today.md) has what waits for you, one thing after the other.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/today.png">
  <img src="docs/pictures/today.gif" alt="Today shows three changes by agents. Ana says yes to two. A number fell from 93 to 61, so she says no and why, and nothing waits any more.">
</picture>

**Your rules, on every page.** You say once [what a page has](docs/kinds.md), and what may stand there.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/kind.png">
  <img src="docs/pictures/kind.gif" alt="Ana types a germination of 960. The page does not take it, because germination goes from 0 to 100. She types 96, and it is saved.">
</picture>

More to see: [an agent writes a page from one sentence](docs/brief.md), [ask the page](docs/comments.md), [one list of tasks for people and agents](docs/tasks.md), [the graph](docs/find.md).

These pictures show the real program with an invented company. A script plays the agents.

<!-- DeepAgent: from here to "end of DeepAgent" can be taken out in one piece. -->
## DeepAgent: an agent that works on its own

It runs on a computer that you choose. You write to it, see what it does, and press **Stop**. It is off until you turn it on. [How it works, and what was not tried](docs/deepagent.md).

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/deepagent.png">
  <img src="docs/pictures/deepagent.gif" alt="Ana writes to the agent stock. It shows each step that it does. She presses Stop, and it has stopped.">
</picture>

In this picture, a script plays the agent and its container. The runner that ends its work is the real one.

**What it reads goes to the model of DeepSeek,** and each piece of work costs money there. Do not use it in a space with pages that must not leave your company.
<!-- end of DeepAgent -->

## When a plain folder is better

If one agent does small tasks and you read all it makes, use a folder of Markdown files. In [a test with one agent](evals/counted/2026-12-25/README.md), that was as good.

**For teams of agents we measured twice, and lost to a shared Git folder twice:**

| | Shared Git folder | Factkeep server |
| --- | --- | --- |
| [First test](evals/swarm/RESULTS.md): right answers, of 400 | **399** | 389 |
| Cost of the models | 3.13 USD | **1.64 USD** |
| [Second, harder test](evals/swarm/RESULTS-2.md): points, of 100 | **97.8** | 85.6 |
| Wrong, lost or doubled answers | 10 | **1** |
| Missing answers | **2** | 78 |
| Cost of the models | 3.61 USD | **2.60 USD** |

In the second test, lists also changed while the agents worked. That is what Factkeep is made for, and the folder was ahead there too. The reports name the reasons, and the faults of the tests.

The server lost no work in 24,279 tasks while programs were killed on purpose. In 1,632 attacks from one space on another, nothing was shown or changed. [Both ran on 28 December 2026](evals/retest/README.md), with scripts in the place of agents.

## What it does not do

- **Everyone in a space can read all of it,** also each agent with a key. Use another space for what is private.
- **It does not correct a page that is out of date,** and does not compare a quote with its source. It tells you, and you decide.
- **You cannot upload a file in the browser.** Excel, Word, PowerPoint and PDF files are only stored and downloaded.
- **Nobody has used it on Linux or Windows,** in Safari, with a screen reader, or behind a real proxy with TLS.
- **No real agent has gone the whole way through [Start](docs/start.md) yet.** Programs that stand in for agents have.

[Limits](docs/limits.md) has the full list.

## Read on

[How to use Factkeep](docs/README.md) lists all pages: for everybody, for who runs the server, and for agents. [Security](SECURITY.md) says how to report a hole.

**To work on it,** read [AGENTS.md](AGENTS.md) and [Architecture](knowledge/Architecture.md). You need [rustup](https://rustup.rs), Node 24 and pnpm 12. The second command runs every check:

```sh
pnpm install
```

```sh
cargo xtask verify
```

## Licence

MIT or Apache-2.0, at your choice.
