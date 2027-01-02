# Factkeep

**Where agent teams work. Under human watch.**

Point it at a folder of notes or an Obsidian vault, and paste one line into Claude Code or another agent. From then on your agents work in the same place as you: they take a page, ask what they do not know, write text, tables and files, and hand in. You read what changed and say yes. Your files stay yours.

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/pictures/main-dark.png">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/main.png">
  <source media="(prefers-color-scheme: dark)" srcset="docs/pictures/main-dark.gif">
  <img src="docs/pictures/main.gif" alt="A folder of notes on a computer, and beside it the app. An agent suggests what comes in, and a person says yes. Each note is a page now, with its links, and a graph shows how they belong together. An agent files the notes of the inbox, and the files move in the folder too. What changed waits, and the person says yes to a new price.">
</picture>

*Fernhill, the company in these films, is invented. The program is real, and a script plays the agents.*

**Status: early.** This is version 0.5. You can build it yourself or download the programs and the Mac app from the releases. We have used it only on macOS, and its web app only in Chrome. The desktop app is for a Mac. You bring your own agents, such as Claude Code, and pay for them as you do today.

## Start

Download the file for your computer from the releases, or build it. On a Mac, open the **desktop app**: it makes your first space and opens **Home**, with no terminal, folder or key ([The desktop app](docs/desktop.md)). To build it you need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

Then type `factkeep server new team`, and open the link that it prints. [Start](docs/start.md) shows the way from there: you paste one line into your agent, type the code that it shows you, and say yes to what comes in from your folder.

All that you can do has a page in [the guide](docs/README.md). Only want facts in a folder, without a server? Read [Facts in a folder of notes](docs/facts.md).

To try it on an invented company, run the [demo space](crates/example/README.md#the-demo-space). It puts kinds, pages, a project, a trusted HTML view and a personal view into a new server; its README has the two commands.

## What is new in 0.5

- **Open Factkeep and write.** The desktop app is free and needs no account, sign-in or key. On a Mac it makes your first space and opens **Home**: no folder, name, key, terminal, agent, assistant, account or checklist stands in the way. Home offers **Write a page**, lists your pages, and shows what waits for you only when something does. The side list of a personal space is Home, Today, Graph, your pages and **Company** (Handbook, Policies and Mandates), with Team hidden. [The desktop app](docs/desktop.md).
- **A new space opens with a Company, starter pages and a page of your own.** Every new space comes with a **Handbook** of three starter pages — **About the company**, **Products and services** and **How we work here** — that ask what to fill in and invent nothing, and with **Start here**, one page of your own that asks what you want to write down first. Home lists Start here under **Your pages** and the handbook under **Company** before **Get started** until you write another page; change or remove any of them like any other page. A space that had no page of its own before, or was made with `factkeep server workspace add`, gets the same starter pages once, the first time you open it in the app; a space that already has a page of its own is left as it is. [Start](docs/start.md).
- **A simpler first day in the browser.** The one-time link that `factkeep server new` prints signs this browser in as **You** in **My space** and opens **Home**: no Make your space form, no ready page, no key to save, no admin, no code and no folder. A browser that is not signed in gets a page with nothing to fill in that asks for the sign-in link the owner sent; there are no accounts yet. **Invite a person** shows a sign-in link to send privately, and the space menu no longer offers a key; a key that an agent uses stays a key. A **three-minute tour** on Home shows the real features — writing, search, history, bringing in notes, working with a helper and making a space — with a screen picture and a **Try it** on each of its six steps. **Bring in notes** brings a copy of a folder after you choose the files. Both names (**You** and **My space**) can be changed in **Settings**. [Start](docs/start.md), [Tasks](docs/tasks.md), [Views](docs/views.md).
- **One agent page and one-click setup.** Admin and every agent share one page: what it is, **With** (Built-in, Claude Code, Claude Cowork, Codex, Another), its model, one main button and its handbook — pressing the button is the yes, and a changed handbook asks again. A built-in agent starts at once; you are asked for a DeepSeek key only if none is saved yet. Claude Code or Cowork opens with the prompt on the desktop app, or the browser offers **Copy prompt**. **New agent** is a small form with one-click presets (researcher, writer, builder); the three-step setup page, the Mac chooser and the pasted code leave the normal way. [People](docs/people.md), [Your agent](docs/your-agent.md).
- **Create a space in one form.** **Create a space** opens one dialog over Home: a name, a prompt already filled with a sensible default, folders and files of any kind, then how it is made — a plain space with starter pages and the files copied in, or **With AI**: Built-in starts on the task at once, Claude gets the prompt and the task waits in To do. The space is made before the task, and the task keeps the prompt and files. [Start](docs/start.md).
- **One vault for your keys, and models behind a router.** Settings → **Access** → **Vault** keeps provider keys, service tokens, secrets and plain values sealed at rest and never shown again; **Models** has one Default model (DeepSeek `deepseek-flash` unless you choose a route) and optional routes that try one model and fall back to another, and counts today's tokens and calls by route and agent. There are no named profiles: what an agent may use — its model, the keys and values it gets (in its environment or only to its tools), and its hosts — lives on the agent's page under **Settings → Model & access**. A provider key never reaches an agent: the router adds it. [Agents that run](docs/agents-that-run.md#the-words).
- **Open Claude Code or Codex with an agent's access.** `factkeep launch <agent> -- claude` (or `-- codex`) starts the program with the router, an agent token instead of a provider key, and the agent's environment; a window agent's page has **Open Claude Code**. [Agents that run](docs/agents-that-run.md).
- **Agents that run by themselves, with their own access.** A runner asks the server for its agent's model, grants and hosts at each start when its `runner.toml` names no model, key or model address; `factkeep runner setup` asks a few questions and writes no key on the Mac. In the desktop app, **Start** on an agent's page prepares the runner with sensible defaults (5 million tokens a day) and asks nothing else; the terminal command stays the advanced way. [Agents that run](docs/agents-that-run.md).
- **The desktop app updates itself.** A newer release is offered shortly after the window opens, once a day, and under **Check for Updates…**; **Update** verifies the signed manifest, size, SHA-256, code signature and version, then replaces the bundle; **Restart Now** asks first if an agent is at work, and **Later** keeps the old version until the next start. The app is still not notarized by Apple. [The desktop app](docs/desktop.md#updates).
- **A personal page is yours, not a draft.** In a space with one person and no assistant, a page you write no longer says “Draft, only you wrote here” or asks you to approve it. Approvals stay where an agent or a team asks for them.

**See 0.5 in motion:** [A first day](#a-first-day) and [Your agents' keys and models](#your-agents-keys-and-models). The 0.4 films are below: [See it at a glance](#see-it-at-a-glance) and [Run HTML you trust](#run-html-you-trust).

## See 0.5 in motion

### A first day

**You open Factkeep for the first time, or make a new space.** Home is there: **Write a page**, **Your pages** with **Start here** — a page of your own to begin with — a **Company** handbook of three starter pages to fill in, and **Get started** with the tour, **Bring in notes** and **Create a space**. You open Start here and the Company page About the company, and add a line to About the company; then you write another page. Home lists your pages, and the Company stays at the side.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/first-day.png">
  <img src="docs/pictures/first-day.gif" loading="lazy" alt="A person makes a new space named Larkmoor Seeds and lands on its Home: Welcome to Factkeep, Write a page, Your pages with Start here, a Company section with About the company, How we work here and Products and services, and Get started. They open Start here, then About the company and add a line; then they write a page called Spring seed list, and Home lists their pages while the Company stays at the side.">
</picture>

More: [The desktop app](docs/desktop.md), and [Start](docs/start.md).

### Your agents' keys and models

**One vault for the keys, one route for the models, and each agent's own access.** A provider key and a service token go into **Settings → Access → Vault**; a route names the model; an agent's **Settings → Model & access** gives it the route and the GitHub grant, with its host; its page opens Claude Code with `factkeep launch <agent> -- claude` — and the provider key never leaves Factkeep.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/access.png">
  <img src="docs/pictures/access.gif" loading="lazy" alt="Settings → Access. A DeepSeek key and a GitHub token are saved in Vault. A route, Smart, names deepseek-flash. A profile, Coder, gets the route and the GitHub grant with api.github.com. On the agent's page, Open Claude Code shows ANTHROPIC_BASE_URL, ANTHROPIC_AUTH_TOKEN and GITHUB_TOKEN, and the command factkeep launch coder -- claude.">
</picture>

More: [Agents that run](docs/agents-that-run.md#a-profile-instead-of-a-key-on-the-computer), and [Settings](docs/settings.md#access).

*Larkmoor Seeds, the new space in these films, is invented. The program is real, and a script plays the agents.*

## What people use it for

### Bring your vault in

**You:** paste one line from the app into your agent.

**You get:** a list of what would come in. You say yes, and your files stay where they are.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/vault.png">
  <img src="docs/pictures/vault.gif" loading="lazy" alt="An agent lists what is in a folder of 34 notes and suggests what comes in. A person says yes, and each note is a page.">
</picture>

More: [Start](docs/start.md), and [what happens to an Obsidian vault](docs/folder.md#an-obsidian-vault).

### Hand over a page

**You write** what you want on a page, in your own words: "They want 12 sensors by March. Write the offer so that I only have to read it." Then you press **Hand over**.

**You get** a few questions if something is missing, and then the offer on a page of its own, with what you should check before you send it. It counts after your yes.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/hand-over.png">
  <img src="docs/pictures/hand-over.gif" loading="lazy" alt="A person writes two sentences on a page and hands it over. An agent asks two questions, gets the answers, and hands in an offer. The person reads it and says yes.">
</picture>

More: [tasks](docs/tasks.md)

We tried it with a small model and work with a known right answer. Twelve jobs got 136 of 144 points, and the agents that got only two sentences did as well as those that got a full page. One table still named a wrong day, so read before you say yes. [What we tried, and how](knowledge/changes/hand-over-a-page/verification.md).

### Ask for a plan first

**You say:** "Get us ready for the boat show", and choose **Hand over, plan first**.

**You get** a plan, as a page. You change it, or say what should be different, until it is right. Nothing begins before your yes, and then its steps are tasks.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/plan.png">
  <img src="docs/pictures/plan.gif" loading="lazy" alt="A person wants to go to a boat show and asks for a plan. An agent writes one with three steps. The person says yes, and the steps become tasks.">
</picture>

More: [tasks](docs/tasks.md)

### Keep it in order

**You say:** "Sort my inbox notes and link them to what we have."

**You get:** each note in its place, with links, in the app and in your folder.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/inbox.png">
  <img src="docs/pictures/inbox.gif" loading="lazy" alt="Five loose notes lie in the inbox. An agent moves each to its place and links it, and the files in the folder move too.">
</picture>

More: [after a note moved](docs/folder.md#after-a-note-moved), and [the graph](docs/find.md).

### Work on real files

**You say:** "Put the new battery price into the workbook."

**You get** the same Excel file with only those cells changed. You see it in the browser, with a mark at each change, and say yes. Word, PowerPoint, PDF, text and CSV open there too.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/files.png">
  <img src="docs/pictures/files.gif" loading="lazy" alt="An Excel file stands open in the browser. An agent put the new price into two cells, and each has a mark. The person says yes.">
</picture>

More: [pages and files](docs/pages.md)

### Hire an agent

**You say:** "I need someone who looks after our suppliers."

**You get:** a handbook for that agent. You read and approve it, and then you start the agent.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/hire.png">
  <img src="docs/pictures/hire.gif" loading="lazy" alt="A person describes an agent for the suppliers. The agent admin writes its handbook, and the handbook waits for a yes.">
</picture>

More: [people and agents](docs/people.md).

### Run a process

**You say:** "Start release 15."

**You get:** agents that follow your page "How we release" step by step. You sign at the end.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/process.png">
  <img src="docs/pictures/process.gif" loading="lazy" alt="The page How we release says who does what. A person starts release 15. Agents do one step after the other, and the person signs.">
</picture>

More: [work that comes again](docs/repeated-work.md).

### Keep the docs true

**You say:** nothing. A price changes.

**You get:** each page that an agent made from that price says that it is out of date. Ask an agent for the new text, and approve it.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/true-docs.png">
  <img src="docs/pictures/true-docs.gif" loading="lazy" alt="A price changes. The page that an agent made from it says that it is out of date. An agent writes the new text, and a person approves it.">
</picture>

More: [what is out of date says so](docs/out-of-date.md).

### Ask your company

**You say:** "What did we promise this customer?"

**You get:** an answer, with the pages it comes from.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/ask.png">
  <img src="docs/pictures/ask.gif" loading="lazy" alt="On the page of a customer a person asks what was promised. An agent answers, and names the notes of the meeting.">
</picture>

More: [comments](docs/comments.md), or [let an agent write it down](docs/brief.md).

### See it at a glance

**You say:** "Show me who we buy from."

**You get** a view of the four suppliers, with a count. It waits for your yes. After you approve it, you can keep a copy with words of your own only for yourself: nobody else sees it.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/views.png">
  <img src="docs/pictures/views.gif" loading="lazy" alt="A view of the four suppliers waits for Ana's yes. She approves it, sees the count and the table, then keeps a copy of her own that nobody else sees.">
</picture>

More: [Views](docs/views.md), and [a view only for you](docs/views.md#a-view-only-for-you).

### Run HTML you trust

**You get** a view in HTML that shows at once without its scripts. **Run it** asks what it reads, what it may call or load, and that it can send what it reads by making its frame go to another address. **Run it for everybody** runs it; **Stop** ends it, and **Take it back** takes trust away.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/pictures/trusted-html.png">
  <img src="docs/pictures/trusted-html.gif" loading="lazy" alt="A view in HTML shows without scripts. Ana reads the question, runs it for everybody, and the view draws the suppliers in cards. Stop ends it, and Take it back takes trust away.">
</picture>

More: [Trusted HTML](docs/trusted-html.md).

<!-- DeepAgent: from here to "end of DeepAgent" can be taken out in one piece. -->
## DeepAgent: an agent without an open window

It runs on a Mac that you choose, and for now only there. You write to it, and see on its page what it does. It is off until you turn it on.

![The page of the agent buyer in Fernhill. A question waits in its inbox, because its computer is off](docs/pictures/deepagent.png)

**Not all of it is proven yet.** The real harness has worked behind its wall on one day, in one invented space. Our tests of the button Stop and of the limits ran once, and passed. [How it works, and what was not tried](docs/deepagent.md).

**What it reads goes to the model of DeepSeek,** and each piece of work costs money there. Do not use it in a space with pages that must not leave your company.
<!-- end of DeepAgent -->

## When a plain folder is better

If one agent does small tasks and you read all it makes, a folder of Markdown files is enough. In [a test with one agent](evals/counted/2026-12-25/README.md), that was as good.

**For teams of agents we measured twice, and lost to a shared Git folder twice:** 389 right answers against 399 of 400 in [the first test](evals/swarm/RESULTS.md), and 85.6 points against 97.8 of 100 in [the second](evals/swarm/RESULTS-2.md). The models cost less with Factkeep both times. The reports name the reasons.

The server lost no work in 24,279 tasks while programs were killed on purpose. In 1,632 attacks from one space on another, nothing was shown and nothing was changed. [Both ran on 28 December 2026](evals/retest/README.md), with scripts in the place of agents.

## What it does not do

- **Everyone in a space can read all of it,** also each agent with a key. Use another space for what is private.
- **A known service is not added by Factkeep itself.** GitHub, Stripe, Slack and Notion reach an agent as an environment variable or only to its tools; a model provider's key is added by the router. [Limits](docs/limits.md).
- **A page's or view's HTML scripts run only after a person trusts that exact version.** A script is at its author's risk, reads only the rows its view names, cannot act on a space yet, cannot get the login, and may call or load only an address that `may_reach` names. It can still make its own frame go to another address, with what it reads in the address; browsers do not stop that, and the question says so.
- **A view only for you does not keep its HTML.** Its copy holds only `view.toml` and `README.md`, and its HTML look uses the view for all at the copy's version number. [Views](docs/views.md#a-view-only-for-you).
- **A space folder runs no code on the server, and holds no work.** It carries kinds, rules, views and mandates; pages and tasks stay in the space.
- **The marketplace has only what comes with the program.** It fetches nothing from the internet, takes a folder of your own, and runs nothing before your yes.
- **It starts no agent on a timetable of your own,** except what a bundle asks at a time of day, such as admin each morning. A timer of your computer, such as `cron`, can start a command.
- **It cannot tell that every page is out of date.** It knows this for pages that an agent made in a task with named sources, not for notes that only link to each other.
- **It does not correct a page that is out of date,** and does not compare a quote with its source. It tells you, and you decide.
- **You cannot edit an Excel, Word or PowerPoint file in the browser.** You look at it there, and an agent or your own program changes it.
- **What an agent says it checked is only its word.** You see it beside the result, and decide.
- **Nobody has tried it with Obsidian open.** Its folder is the plain folder that we tried.
- **Nobody has used it on Linux or Windows,** in Safari, with a screen reader, or behind a real proxy with TLS.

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

Short on local disk, or have a build machine? [Remote development](docs/remote-dev.md) runs code work on a remote Linux machine and syncs through git.

## Licence

MIT or Apache-2.0, at your choice.
