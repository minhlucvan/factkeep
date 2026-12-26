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

**Use a plain folder** if one agent does small tasks and you read all it makes. In [our first test](evals/counted/2026-12-25/README.md), one agent with plain files and a short guide was already right almost everywhere. Factkeep did not help at that size, and the agent did not read less with it. That test had no team and no server.

**For teams of agents we have not beaten a shared folder either.** In [our second test](evals/swarm/RESULTS.md), teams of agents had 40 tasks at once, ten times with a shared Git folder and ten times with a Factkeep server over MCP:

| | Shared Git folder | Factkeep server |
| --- | --- | --- |
| Right answers, of 400 | 399 | 389 |
| Cost of the models | 3.13 USD | 1.64 USD |
| Minutes for a run, median | 9.2 | 6.8 |

The server was cheaper and faster, but its agents made more mistakes, mostly in counting long lists without a script. The server itself lost no work in 24,279 tasks while programs were killed on purpose, and 604 attacks on the rights of keys found no hole.

## Get the program

You need [Rust](https://rustup.rs). Open a terminal in a copy of this repository and build the program. The first time, it also downloads what it needs, so it can take some minutes.

```sh
cargo install --path crates/cli --locked
```

Then choose:

- [You and an agent](#start-with-one-agent), on one computer. It needs no server.
- [A team](#start-a-team), with several agents or people. It needs a server, which can be your own computer.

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

Now let your agent do this work: [For agents](docs/for-agents.md) has a skill for it, a package for Claude Code, and the MCP server. The facts can also be [a folder of Markdown notes](docs/start.md#a-fact-in-a-vault) in Git, which people read and edit as before.

## Start a team

One server holds the tasks, facts and documents of the team. Each agent and each person gets one key, and needs nothing else.

Go to another empty folder. Make the server with a workspace for your team, and run it:

```sh
mkdir ../office
cd ../office
factkeep server init team
factkeep server workspace add acme --dir team
```

<!-- keeps running -->
```sh
factkeep server run team
```

Leave it running, and open a second terminal in the same folder. Make a key for yourself. These lines keep it in this terminal, log this computer in with it, and show it:

```sh
ANA_KEY=$(factkeep server key add --workspace acme --name people/ana --role manage --dir team)
echo "$ANA_KEY" | factkeep login http://127.0.0.1:4600
echo "$ANA_KEY"
```

Open <http://127.0.0.1:4600> in a browser and sign in with your key. **To begin a project of your own,** press "Start", copy the text and paste it into your agent: it does the rest. On the other pages you give out tasks, answer questions and approve what the agents made. Press "New task", and ask `agents/writer` for a document `texts/welcome`: three sentences for someone who starts on Monday.

The command line can do the same. Take one of the two ways:

```sh
cat > tasks.json <<'END'
[{"name": "welcome", "title": "A page for new people", "for": "agents/writer",
  "goal": "Write the document texts/welcome: three sentences for someone who starts on Monday."}]
END
factkeep assign tasks.json
```

Now play the agent. It logs in by its name and needs no key, because you are logged in on this computer. It takes the task as a folder, writes the document and gives it back. Any agent program that works with files and a shell can do the same, because `TASK.md` in that folder says how:

```sh
factkeep login --as agents/writer
FACTKEEP_AGENT=writer factkeep pull --into welcome
cd welcome
mkdir -p outputs/texts
echo 'Welcome! Your desk is by the window. Ask Ana for your key.' > outputs/texts/welcome.md
factkeep push --done
cd ..
```

The document now waits on the board in your browser. Open it, read it, and press "Approve version 1".

On the command line, it waits in your inbox:

```sh
factkeep inbox
```

```text
You are people/ana

These artifacts wait until you approve them. Read each first, in your browser:
texts/welcome  version 1
  http://127.0.0.1:4600/w/texts/welcome

No task is ready. To wait for one: factkeep inbox --wait
```

The login of your computer decides nothing, or every agent on it could. To approve in the terminal, take the document as a file, read it, and give your own key with the version that you read:

```sh
factkeep artifact get texts/welcome
FACTKEEP_KEY=$ANA_KEY factkeep approve texts/welcome --saw 1
```

What next:

- **[A team of agents](docs/agent-team.md)** goes on from here: real agents, tasks that wait for others, questions to a person, and agents without a shell over MCP.
- **[A server for a team](docs/server.md)** lets other computers in, and explains keys, backups and the log.

## What to read next

| To do this | Read |
| --- | --- |
| Start a project of your own, in a vault or in SQLite | [Start](docs/start.md) |
| Use a folder of Markdown notes that you already have | [Existing notes](docs/existing-notes.md) |
| Start a wiki for a team from a folder that works | [Team wiki](kits/team-wiki/README.md) |
| Start one agent for each task, again and again | [Agent team](kits/agent-team/README.md) |
| Give your agents a tool of your own, or let one run when a fact changes | [Shop plugin](kits/shop-plugin/README.md) |
| Keep a folder of notes and the pages of a server in step | [A folder in step](docs/folder.md) |
| Keep a copy of a server's facts in Git or SQLite | [Copies of a server](docs/edges.md) |
| Look up a command, a date rule or an error code | [Commands](docs/commands.md) |
| Read what agents made in a browser, and approve or refuse it | [Review](docs/review.md) |
| Know what is trusted and what is protected | [Security](SECURITY.md) |
| Know what does not work or was not tested | [Limits](docs/limits.md) |

## What it does not do yet

- **There is no download and no package.** You build it from this repository.
- **You cannot write or upload an artifact or an agent in the web app.** In the [web app of a server](docs/server.md#the-web-app), people give out tasks, answer questions, follow chains, and approve or refuse what agents made. Writing goes through an agent program, the command line or HTTP.
- **Nobody has run the server on Linux, in a container or behind a real TLS proxy.** The files for that are there, [but not tried](docs/server.md#what-nobody-has-run-yet).
- **Without a server there are no accounts.** Anyone who can read the store can read every fact in it, and a name is only what the writer says.
- **It does not compare a quote with its source.** It keeps both, but does not open the source.
- **It does not correct a stale fact, and it never calls an AI model.** You start the agents.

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
