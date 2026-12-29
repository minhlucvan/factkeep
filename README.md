# Factkeep

Sam builds software with five coding agents, and each new one makes the same mistake. Four times, a version went out that nobody could install. Then one agent wrote down why, Sam said yes to it, and the next agent began by reading it.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/pictures/sam-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/sam.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/sam-dark.gif">
  <img src="docs/pictures/sam.gif" alt="Sam builds software with five coding agents, and each new one makes the same mistake. Today one of them writes down why. Sam reads it and says yes. The next morning a new agent starts, gets it with its first words, and does it right.">
</picture>

*Sam, and Ana further down, are invented. The program in the pictures is real, and a script plays the agents.*

Factkeep is where people and agents write on the same pages. Each new agent starts with the handbook that you said yes to. Each version stays, with who wrote it and what it rests on.

**9:04, a mail to Ana: "We close on Friday."** She sells seeds, and buys some of them there.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/pictures/mail-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/mail.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/mail-dark.gif">
  <img src="docs/pictures/mail.gif" alt="A supplier writes to Ana that it closes on Friday. Seven of her seeds come from there. She gives an agent the search for new sources, and Tom the calls. In the evening seven answers wait for her, and she says yes to each.">
</picture>

More from their week: [an order that nearly went out wrong](docs/out-of-date.md), [a customer on the phone](docs/comments.md), and [a number on Monday that looks wrong](docs/today.md).

**Status: early.** This is version 0.2, and you build it yourself. We have used it only on macOS, and its web app only in Chromium. You bring your own agents, such as Claude Code, and pay for them as you do today.

## Start

You need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

Then type `factkeep server new team`, and open the link that it prints. [Start](docs/start.md) shows the way from there: your folder of notes comes in, your agents get to work, and you decide in the browser.

One agent, and no server? Begin with [facts in a folder of notes](docs/facts.md), then [teach your agent](docs/your-agent.md).

<!-- DeepAgent: from here to "end of DeepAgent" can be taken out in one piece. -->
## DeepAgent: an agent that works on its own

It runs on a computer that you choose. You write to it, see what it does, and press **Stop**. It is off until you turn it on. [How it works, and what was not tried](docs/deepagent.md).

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/lunch.png">
  <img src="docs/pictures/lunch.gif" alt="At lunch Ana sees that an agent counts the tomatoes, and she meant the peas. She stops it, writes what she meant, and it goes on with the peas.">
</picture>

Here a script plays the agent, its container and its model. The program that stops it is the real one.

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
