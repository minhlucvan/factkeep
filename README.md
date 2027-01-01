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

**Status: early.** This is version 0.4. You can build it yourself or download the programs and the Mac app from the releases. We have used it only on macOS, and its web app only in Chrome. The desktop app is for a Mac. You bring your own agents, such as Claude Code, and pay for them as you do today.

## Start

Download the file for your computer from the releases, or build it. To build it you need [Rust](https://rustup.rs) and a C compiler. In a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

Then type `factkeep server new team`, and open the link that it prints. [Start](docs/start.md) shows the way from there: you paste one line into your agent, type the code that it shows you, and say yes to what comes in from your folder.

All that you can do has a page in [the guide](docs/README.md). Only want facts in a folder, without a server? Read [Facts in a folder of notes](docs/facts.md).

To try it on an invented company, run the [demo space](crates/example/README.md#the-demo-space). It puts kinds, pages, a project, a trusted HTML view and a personal view into a new server; its README has the two commands.

## What is new in 0.4

- **Views.** A view shows numbers, rows and charts of your pages, always as you may read them. Make one with an agent or from a folder, try it on a draft, put it on a page or on top of a kind, and switch it off everywhere with one switch. [Views](docs/views.md).
- **A view only for you.** Whoever may write can keep a change of a view on their own desk, with **Only for me** where the view or its draft stands. It needs no yes, shows with **Yours** wherever the view stands, and nobody else sees it. A personal copy holds only `view.toml` and `README.md`; an HTML look still uses the view for all at the copy's version number. When the view for all changes, choose **Take it** or **Keep mine**. [Views](docs/views.md#a-view-only-for-you).
- **HTML and JavaScript that you trust.** A page or view in HTML can run its scripts after a person runs that exact version, with **Run it for me** or, where they may approve, **Run it for everybody**. A trusted script stays apart from the app, reads only the rows its view names, and may call or load only the addresses named in the view. It can still make its own frame go to another address, with what it reads in the address; browsers do not stop that, and the question says so. **Stop** ends it on your screen; **Take it back** takes trust back. No agent or mandate can trust it. [Trusted HTML](docs/trusted-html.md).
- **How a space is built, as one folder.** Kinds, rules, views and mandates stand in files. Change them, try them on a copy, and hand them in: a person reads in plain words what is new, what changes and what goes, and says yes once. [Spaces as code](docs/space-code.md).
- **Agents that run by themselves.** A runner starts an agent on a Mac behind a wall, with its own folder, no key, and limits that no page can widen. Write to it on its page, see what it does now, and press Stop. The marketplace has agents and plugins that come with the program, and takes a folder of your own. [Agents that run](docs/agents-that-run.md) and [DeepAgent](docs/deepagent.md).
- **One page for each agent.** What it does now, what it asks you, its tasks, its journal and its settings. Its handbook and skills are pages too, and a change there waits for your yes. Write to an agent in a window and bring one back when its window is gone. [People and agents](docs/people.md#the-page-of-an-agent).
- **Use the app without a mouse.** `?` shows the keys that work where you are. Select whole parts of a page, ask an agent for other words, and make a macro do several changes. [The keys](docs/keys.md).
- **Factkeep as a program on your Mac.** Open it like any other: the server is inside, and you need no terminal, no address and no key. A download for Apple silicon and Intel Macs comes with each release. [The desktop app](docs/desktop.md).

**See the new views in motion:** [See it at a glance](#see-it-at-a-glance) and [Run HTML you trust](#run-html-you-trust).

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
