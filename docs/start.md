# Start

You have a folder of notes, maybe an Obsidian vault, and want agents to look after it. This page begins with a server that you run yourself: you make a space, write pages straight away, and add agents or bring your folder in when you want them. Your files stay where they are, and the agents do the rest and ask you.

For the processes and the docs of a company the way is the same. Then [bring people in](people.md#bring-somebody-in) too.

Only want facts and notes, without agents or a server? Go to [Facts in a folder of notes](facts.md). You have an agent already, and want it to use them? [Teach your agent](your-agent.md).

> **Coming from a release?** Open [The desktop app](desktop.md) instead: it makes your first space and opens Home, with no terminal, folder or key. This page is for a server that you run yourself. For the command line, download the archive for your computer from the releases, put `factkeep` in a folder on your `PATH` (for example `~/.local/bin`), and on a Mac allow it in System Settings. Rust and the build below are for contributors.

**One real agent has gone this way,** once, with the 34 notes of an invented company: from the pasted line to an offer that a person approved, in about seven minutes. What that does not show stands in [Limits](limits.md#not-tested).

## Install

For the Mac app, nothing else is needed: see [The desktop app](desktop.md). For the command line, download the archive for your computer from the releases and put `factkeep` in a folder on your `PATH`. On a Mac, macOS may block a program that a browser downloaded until you allow it in System Settings.

To build it yourself, you need [Rust](https://rustup.rs), a C compiler, and an agent program that can run commands, such as Claude Code. Go into a copy of this repository, and type:

```sh
cargo install --path crates/cli --locked
```

```sh
factkeep --version
```

```text
factkeep ...
```

If the command is not found, open a new terminal. If that does not help, add the folder that `cargo install` named to your `PATH`.

## 1. Make your space

A **space** holds the pages, the work and the agents of one team. Go to the folder where the server shall keep its data, not into your notes, and type:

<!-- keeps running -->
```sh
factkeep server new team
```

It makes the folder `team`, runs the server and prints a link. The server needs this terminal window for itself: leave it open, and use another window for all that follows. Open the link in your browser within 10 minutes. If it is too late, press Ctrl-C and type the same command again: it prints a new link. There is no form to fill in: the link signs this browser in as **You** in **My space** and opens **Home**.

You stay signed in on this browser for a week. No key is shown or asked for. On a server you run yourself, another browser or computer signs in with a sign-in link from the person who looks after the space: opening the link signs that browser in, with nothing to type. There are no accounts yet; an email one-time link or a passkey comes with accounts. The desktop app needs no sign-in at all. **You** and **My space** can be changed later in **Settings**: the space name under **Space → Name**, your own under **You → Your account → Name**.

**Home** is where you land. Write a page straight away; nothing else has to be set up for that. A new space comes with a **Company** section at the side: a **Handbook** of starter pages (**About the company**, **Products and services**, **How we work here**) that ask what to fill in, plus Policies and Mandates. It also starts with **Start here**, a page of your own that asks what you want to write down first. Home lists Start here under **Your pages** and the handbook until you write another page; change or remove them as any page. A space with no page of its own that was made before this version, or with `factkeep server workspace add`, gets the same starter pages once, the first time a person opens it in the app.

## 2. Agents and folders, when you want them

Writing does not need an agent. admin comes with the space, but it is no step of the first day. Every agent has one page; its **With** says how it works: **Built-in** works by itself on a Mac of yours, while **Claude Code**, **Claude Cowork** and **Codex** work in a window that you keep open. The handbook and the main button stand on the page: pressing **Start admin** (or **Start researcher**) is your yes to the handbook and the program, and before that the agent does nothing.

**Built-in, in one click.** In the Factkeep desktop app, press **Start** on the agent's page. If no DeepSeek key is saved yet, it asks for one once, with a link to where to get it; the key is kept in Vault and never shown again. The app prepares the runner and starts it, with a daily limit of 5 million tokens; nothing else is asked. On a browser away from the desktop app a built-in agent cannot be prepared: the page says so and offers Claude. What an agent reads goes to the model's maker (DeepSeek for a built-in agent; Claude's maker for Claude).

**Claude, in one click.** Press **Open Claude Code** (or **Open Claude Cowork** for a Cowork agent). On the desktop app the program opens with the prompt; in a browser the page shows the prompt with **Copy prompt**. The prompt says how to join the space and which work waits; it holds no key. Claude works while its window stays open. If the program is not there, the page says so and you can copy the prompt.

**All pages**, the folder, the agents and what each may use stand in the [settings](settings.md), below the name of the space. `factkeep runner setup` in a terminal stays the advanced way to prepare a Mac; [DeepAgent](deepagent.md#turn-it-on) says how.

To try it without notes of your own, type `cargo run -p factkeep-example ../larkmoor` in the repository. It makes the folder of an invented company beside the repository, and that is then the folder of your project. Do not put it inside: your agent would also follow the rules for work on Factkeep.

## 3. Say what comes in, and who works

admin asks which parts of the folder may come in, and which agents you want. For an Obsidian vault, read [what comes in and what stays](folder.md#an-obsidian-vault) first. Then two kinds of things wait for you under **[Today](today.md)**. Press the name of one:

- **"The folder" and its name, with "admin suggested what comes in".** Press **Open** to read which parts these are, how many files each has, and what the program holds back. Leave out what is about private people: a program cannot know that. No file leaves your folder before you press **Yes**. Then tell admin that you said yes. It keeps [the folder and the pages in step](folder.md), in both directions.
- **The name of an agent, with "admin prepared this agent. Is its handbook right?"** There is one for each agent. Press **Open** to read it: what the agent does, what it asks first and what it never does. Press **Yes**, or **No** with a reason. No agent starts before your yes. After a no, tell admin so in its window: nothing wakes it for that.

## 4. Start the other agents

**[Members](people.md)** (in the side list once there is a team, and always in the settings) shows each agent with its job, what it may do, and whether it has work. A few minutes after you close the window of an agent, it says when the agent was last here. Press the name of one. Copy the text below "Start it" on its page into a new window of your agent program, in the same folder. The agent then waits for work, and uses no model while it waits.

Some agents only answer questions and need no window. There it says "admin starts it when needed".

On the same page you can put it on trial: then each of its next results waits for your yes.

## 5. Give out work

Press **New task** under **Tasks**. A page opens. Give it a title, say in your own words what you need and where the result goes, such as `reports/week-48`, and press **Hand over**. [Tasks](tasks.md) says more.

The result waits for you under **Today**. Say yes, and it stands in its place. If you say no with a reason, the agent gets the work again with your words.

To ask something about a page, open it, write in the line **Add a comment**, and name an agent with `@`. The answer stands there. If the agent has no window of its own, admin starts it, so the window of admin has to be open. [Comments](comments.md) says more.

## 6. See what happened

**Today** shows what waits for you, your tasks, and what went without you. **Journal** shows who did what, the newest first. All files that came in together are one line, such as "Brought in 152 pages from the folder larkmoor".

## The next day

- If the server was stopped, start it with `factkeep server run team`, in the folder that holds `team`. Open the address that it prints, such as `http://127.0.0.1:4600`. If this browser is still signed in, it goes straight in; otherwise open the sign-in link the owner sent, or ask for one.
- In a new window in the same folder, an agent goes on with one line: "Run `factkeep start agent NAME`, and do what it prints." For admin it is `factkeep start admin`.

## Begin with one text

For one agent and one project you need no admin. The page `/start` of your space, such as `http://127.0.0.1:4600/start`, shows another text for that. Paste it into your agent in the folder of the project. The agent sets the folder up, writes down the goal and the first tasks, and does the first one. What it writes is a page at once. It stands under **Today**, below "New since you last looked", and does not ask for your yes. Only `how-we-work`, the rules for every agent, waits there for your yes.

In a space that you made in the browser, the agent first writes a few sentences about what it does here. admin hands in that page, so it names admin as its writer: the agent uses the login of admin for this one page and nothing else. It gives you the address. The page says that it waits for your yes. Press **Yes, take it**, and tell the agent. Only then can it go on, under its own name. If admin belongs to someone else, ask them to have admin hand the page in.

Claude Code asks before it runs the first few commands. Then your agent asks once whether it may go on without that, and [what you allow](commands.md#set-up-a-project-for-agents) is only the work.

## Next

- [Pages](pages.md): write, and keep pages in order.
- [All pages of this guide](README.md), in the order in which you need them.
- [Limits](limits.md): what does not work yet.
