# Factkeep

**Your folder of notes, looked after by agents.**

Point Factkeep at a folder or an Obsidian vault. Agents file, link and update it, and run your company's processes from it. Your files stay yours, and what counts is what you approved.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/pictures/main-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/main.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/main-dark.gif">
  <img src="docs/pictures/main.gif" alt="A folder of notes on a computer, and beside it the app. An agent suggests what comes in, and a person says yes. Each note is a page now, with its links, and a graph shows how they belong together. An agent files the notes of the inbox, and the files move in the folder too. What changed waits, and the person says yes to a new price.">
</picture>

*Fernhill, the company in all pictures, is invented. The program is real, and a script plays the agents.*

**Status: early.** This is version 0.2, and you build it yourself. We have used it only on macOS, and its web app only in Chromium. You bring your own agents, such as Claude Code, and pay for them as you do today.

## Start

You need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

Then type `factkeep server new team`, and open the link that it prints. [Start](docs/start.md) shows the way from there: you paste one line into your agent, it suggests what comes in from your folder, and you say yes in the browser.

## What people use it for

### Bring your vault in

**You:** paste one line from the app into your agent.

**You get:** a list of what would come in. You say yes, and your files stay where they are.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/vault.png">
  <img src="docs/pictures/vault.gif" loading="lazy" alt="An agent lists what is in a folder of 34 notes and suggests what comes in. A person says yes, and each note is a page.">
</picture>

### Keep it in order

**You say:** "Sort my inbox notes and link them to what we have."

**You get:** each note in its place, with links, in the app and in your folder.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/inbox.png">
  <img src="docs/pictures/inbox.gif" loading="lazy" alt="Five loose notes lie in the inbox. An agent moves each to its place and links it, and the files in the folder move too.">
</picture>

### Hire an agent

**You say:** "I need someone who looks after our suppliers."

**You get:** a handbook for that agent. You read and approve it, and then you start the agent.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/hire.png">
  <img src="docs/pictures/hire.gif" loading="lazy" alt="A person describes an agent for the suppliers. The agent admin writes its handbook, and the handbook waits for a yes.">
</picture>

### Run a process

**You say:** "Start release 15."

**You get:** agents that follow your page "How we release" step by step. You sign at the end.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/process.png">
  <img src="docs/pictures/process.gif" loading="lazy" alt="The page How we release says who does what. A person starts release 15. Agents do one step after the other, and the person signs.">
</picture>

### Keep the docs true

**You say:** nothing. A price changes.

**You get:** each page that an agent made from that price says that it is out of date. Ask an agent for the new text, and approve it.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/true-docs.png">
  <img src="docs/pictures/true-docs.gif" loading="lazy" alt="A price changes. The page that an agent made from it says that it is out of date. An agent writes the new text, and a person approves it.">
</picture>

### Ask your company

**You say:** "What did we promise this customer?"

**You get:** an answer, with the pages it comes from.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/ask.png">
  <img src="docs/pictures/ask.gif" loading="lazy" alt="On the page of a customer a person asks what was promised. An agent answers, and names the notes of the meeting.">
</picture>

<!-- DeepAgent: from here to "end of DeepAgent" can be taken out in one piece. -->
## DeepAgent: an agent without an open window

It runs on a Mac that you choose, and for now only there. You see each step, and you can press **Stop**. It is off until you turn it on. [How it works, and what was not tried](docs/deepagent.md).

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/deepagent-work.png">
  <img src="docs/pictures/deepagent-work.gif" loading="lazy" alt="DeepAgent compares the suppliers. A person watches its steps, stops it, writes one sentence, and it answers.">
</picture>

In this picture, a script plays the agent. The runner, the wall around the agent and Stop are the real ones.

**What it reads goes to the model of DeepSeek,** and each piece of work costs money there. Do not use it in a space with pages that must not leave your company.
<!-- end of DeepAgent -->

## When a plain folder is better

If one agent does small tasks and you read all it makes, a folder of Markdown files is enough. In [a test with one agent](evals/counted/2026-12-25/README.md), that was as good.

**For teams of agents we measured twice, and lost to a shared Git folder twice:** 389 right answers against 399 of 400 in [the first test](evals/swarm/RESULTS.md), and 85.6 points against 97.8 of 100 in [the second](evals/swarm/RESULTS-2.md). The models cost less with Factkeep both times. The reports name the reasons.

## What it does not do

- **Everyone in a space can read all of it,** also each agent with a key. Use another space for what is private.
- **It has no calendar.** Nothing starts each Monday by itself.
- **It cannot tell that every page is out of date.** It knows this for pages that an agent made in a task with named sources, not for notes that only link to each other.
- **It does not correct a page that is out of date,** and does not compare a quote with its source. It tells you, and you decide.
- **You cannot upload a file in the browser.** Excel, Word, PowerPoint and PDF files are only stored and downloaded.
- **Nobody has tried it with Obsidian open.** Its folder is the plain folder that we tried.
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
