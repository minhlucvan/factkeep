# Design

## What was looked at

On 28 December 2026, with the documents and the source of `dsh` at 0.4.0-rc.1, and a copy of 0.2.2-rc.3 on a Mac.

| Seen | How |
| --- | --- |
| Started with `--profile acp`, it was ready after 3.4 seconds, used about 230 MB, opened no port and ended by itself | Run once, without a network and without a key |
| 0.4.0-rc.1 in our container was ready after 2.2 seconds and used 182 MB while it waited | Run with a stand-in for the model |
| It has a shell, files, subagents, skills, web search, goals and MCP | Read in its list of parts |
| Its sandbox leaves reading and the network open | Read in the source: the profiles for macOS and Linux |
| It sends reports of its use unless that part is switched off | Read in its list of parts |

What the trial found stands in [verification](verification.md).

## Who does what

```text
 person ── page ── server ◄── calls ── runner ──┬─ lines of JSON ── wall: dsh, one folder
                                                └─ starts ── proxy ◄── all traffic of the agent
                                                               ├─► the model      (adds the key, counts)
                                                               ├─► Factkeep /mcp  (adds the login)
                                                               └─► allowed hosts
```

- **The server starts nothing.** It keeps messages and tasks and passes on the live work.
- **The runner** claims, starts, stops and asks the server for news with the waiting call that we have.
- **The proxy** is `factkeep` itself, as a second program outside of the wall. It listens on one port of this computer, the only one that the wall lets the agent reach, and answers only to the secret word of this start. It stands behind a wall of its own, which leaves it its folder for the log and the count, and the ports of the allowed hosts, the model and Factkeep.
- **The keeper** is a third small program of ours that nobody can speak to. If the runner is killed, it ends what is left behind the wall of the agent. The proxy cannot do that, because its own wall lets it start nothing.
  - **Who ends it:** the runner. When a session ends, the runner ends all behind the wall, takes the mark of that wall away and closes the input of the keeper. The keeper finds no mark and ends. If the runner could not end everything, the mark stays, and the keeper tries once more before it ends.
  - **If it is killed itself,** nothing changes for a Stop, because the runner does that alone. Only if the runner is killed too, a program of the agent can go on. Its proxy ended with the runner, so it has no model, no login and no network. The next start of the runner finds the mark and ends it before anything else. Nobody watches the keeper meanwhile. The agent cannot kill it: its wall lets it send signals only to what stands behind the same wall.
  - **What it ends:** only what macOS says stands behind the one wall whose mark the runner named, over its input, before the agent began. Each start has a mark with a new name, in the folder of its own agent. A program that may also read the file beside the marks, which every ordinary program may, is left alone. Right before each signal it looks whether the number still belongs to the same program.
- **The wall** is `sandbox-exec` of macOS with a profile of ours. The trial and the first version used containers. The owner decided on 29 December 2026 to drop Docker: see [D-the-wall-is-ours](../../decisions/D-the-wall-is-ours.md).

## How we speak with dsh

| Way | Why not, or why |
| --- | --- |
| One start for each task (`headless`) | No messages and no lasting session. Good enough for the trial, and used there |
| Its own SDK protocol | Tells more, but has no call to cancel, and only `dsh` speaks it |
| Its web app | Opens a port that controls the agent. The published hole was there |
| **Agent Client Protocol over standard input and output** | Sessions that come back, live news, cancel, MCP servers. Chosen |

It takes one prompt at a time for each session. So a message during work waits until that turn ends, and "Stop and say this" cancels first. The answer to a request for permission is always no, because behind the wall nothing should ask.

**The trial showed four things that the runner must do:**

- **Stop ends everything behind the wall, not only the turn.** A cancel ended the turn in 3 seconds and the command with it, but a program that the command had put into the background went on. So the runner cancels, and then ends all that stands behind the wall, also what left its parent and its group. The session comes back behind a new one with all that was said.
- **The end of a turn is not the end of the work.** The agent started a command, ended its turn, and the command went on. So a task ends with its wall, and "Stop" is there as long as something runs behind it.
- **The runner names the model.** This protocol takes `deepseek-v4-flash` if nobody does.
- **The runner looks for the server first.** `dsh` begins no session if an MCP server is away.

**The exact version counts.** The makers promise breaking changes, so the bundle names its lock file. The one on the computer must be the same, byte by byte. A new version is a new lock file, a new version of the bundle, and two new approvals. The installed programs themselves are not compared.

## The bundle

```toml
name = "dsh"
version = "0.1.0"
protocol = 1

[harness]
about = "Runs agents with the DeepSeek Harness"
lock = "package-lock.json"
run = ["dsh", "--profile", "acp"]
keeps = [".dsh/sessions", ".dsh/storages"]

[harness.env]
DEEPSEEK_BASE_URL = "{proxy}/model"

[pages.agents]
title = "DeepAgent"
shows = "agents"
```

`shows` names a part that the app has. In this change there is one, `agents`. We add a second one when a second bundle needs it. A page made by the bundle itself was rejected: code of a plugin in the browser would act with the rights of the person who looks.

`[harness.env]` switches off its reports of use and its questions for a permission. It cannot set what the wall and the proxy need, such as `PATH` and `HOME`. Its own sandbox is not the wall.

**The settings begin anew each time.** `dsh` writes them into its home folder, so an agent could change them. Before each start the home folder is emptied, except for what `keeps` names: the sessions. `dsh` then lays its settings out again.

## The settings of the computer

```toml
[bundles."plugins/dsh"]
sha256 = "…"
env = { DEEPSEEK_KEY = "…" }

[agents."agents/builder"]
harness = "plugins/dsh"
programs = ["/the/folder/of/dsh", "/the/folder/of/node"]
model = "deepseek-flash"
model_at = "https://api.deepseek.com/anthropic"
key = "DEEPSEEK_KEY"
hosts = ["github.com", "registry.npmjs.org"]
tokens_per_day = 5_000_000
memory_mb = 2048
processes = 256
disk_mb = 10_240
free_mb = 5_120
takes = "every task for it"
hours = 4
```

`programs` names the only folders beside those of the system that the agent may read and run. The first one holds the harness. `model_at` stands here and not in the bundle, because the key goes there. Without `takes` it does no task that is not a question to a tool. `hours` is a number up to 24, for one task or for the answer to one message.

In the trial, which ran in containers, 2 processors, 2 GB and 256 processes were enough, and the most that was used was 337 MB. Large builds need more, and then the owner of the computer writes more. 5 million tokens are about 140 tasks as small as those of the trial. `hours` and `disk` are still guesses. Without `tokens_per_day` or `programs` the runner refuses the agent, so nobody runs one without a limit. The key stands where the settings of scripts stand today, until `keep-secrets` has a better place. The runner refuses a file with a key that others can read. If the owner accepts `keep-secrets`, the proxy uses its code to add the key, so that there is one such place and not two.

`factkeep runner check` stands in the place of the agent and tries the walls: the files, ports, sockets, services and programs of this computer, the internet, its names, the proxy without its secret word, hosts that are not allowed, and a program that left. For the addresses, the proxy of this check allows their names, so it is the address that is refused. It says in one line each what held. What tries them is Factkeep itself, so it needs nothing from the harness. The runner does the same once after each start, before the first work of an agent.

**An agent answers a tool first.** The runner of 0.1 starts an agent when a question to a tool waits for it. An agent with a harness takes the same way, so it does not wait for the runner for any task. Each question gets a new session in the same folder: old talk would only cost tokens and mix two questions. Tasks and messages share one session that lasts.

## The walls

| Danger | What holds it | What is left |
| --- | --- | --- |
| It reads files of the computer | Only its own folder and the programs are open. No home, no key, no keychain | A hole in macOS itself: the agent runs as the person |
| It reaches the server or other computers nearby | The proxy refuses private and local addresses, also if a name leads there | Only `/mcp` of its own space, with its own login |
| It sends something out | Only allowed hosts, on port 443, and the name inside the connection must be the same | **Whoever may write to an allowed host can send data there.** The page of the runner says so |
| It takes a key | It has none. The proxy answers only to the secret word that this one agent has | It can use up the limit of the day |
| It lets the model reach out | Each call is written anew: the model of the settings, only known fields, only tools that run behind the wall, no address to fetch | What it reads still goes to the model |
| It spends too much | Before each call the proxy sets aside the most that it can cost, and refuses if that is over the limit | The counts are those of the model's own answer. A call that the model refuses with 400 to 499 counts as nothing, and one that fails counts whole |
| It fills the disk | It can write only in its own folder. The folder is measured each minute, and too much stops the session. What cannot be measured counts as too much | It can be over for a minute. The runner starts nothing if the disk has too little left |
| Text gives it orders | It can only propose, and reads facts as data | It can still do bad work. A person or a mandate sees it |
| It uses up the computer | Memory and programs are counted once a second, and too much ends it. It comes after the person's own programs | It can be over for a second. Nothing holds the processors |
| The runner's user is powerful | The runner refuses to run as root | The agent has the user of the person, and only the wall between |

**For work or code that nobody trusts, use a computer of its own.** We say so in the guide, and do not call the wall safe against it.

## Sessions

- **One agent, one folder, one session** on a runner. `at_once` stays 1 for an agent with a harness. Two copies in one folder would write over each other.
- **What starts it:** a task for it, or a message. Without either, nothing runs and nothing is paid. The harness ends as soon as nothing more waits, and the session comes back with the next one in about a second. So an idle container costs nothing, and what a turn left running ends too. The spec allows ten minutes.
- **Work:** the runner claims, gives the task as a prompt, and renews the claim while the agent works, up to `hours`. The agent hands in over MCP. If the turn ends without that, the task is given back with the reason, as the runner does today.
- **Its instructions** are the approved version of its folder, with its skills. They are written into its own folder in the forms `AGENTS.md` and `SKILL.md`, which `dsh` reads.
- **The server cannot be reached:** the agent goes on until its claim ends. Then the runner stops it, because someone else may have the task. So "Stop" reaches a lost computer at that time at the latest, and the page says that it has not arrived yet. Work without a claim, such as an answer to a message, ends after an hour without the server.
- **A renewed claim gets a new number,** and the number before is refused, as the specs promise. So the agent is told to send again with the number that the refusal names.
- **Five sessions in a row without a result:** the runner writes a Stop with the reason, as the agent. A Stop of a person, an empty budget and a server that is away do not count.
- **A runner that was killed** gives back at its next start what it held, so nobody waits until the claim ends.
- **"Off" is also a file on the computer of the agent.** No server can take it back. `factkeep runner on` removes it.

| Button | What happens | What starts it again |
| --- | --- | --- |
| Stop | The turn is cancelled and everything behind its wall is ended. Its task is given back | A message, or "Go on" |
| Turn off | The same, and it starts no more | Only someone at that computer |

## Messages

A message is one record below `sys/messages/`, under the name `_message`: who, when, the words, and what became of it. It is a new name that belongs to Factkeep.

- **People with `work` or more write.** Whoever reads the space reads the messages.
- **An agent is given only messages to itself.** It answers with the last words of its turn. This is no wall: `factkeep find --scope sys/messages`, the history and the store show all messages to every key that reads the space, also to other agents. Walls for places come after 0.2.
- **What nobody but the runner may say** ("on", "go on", "done") does not come from behind the wall: the proxy lets only `/mcp` through, and no tool there writes a message. The login itself could say it.
- **Marked first, then given.** If the runner dies in between, the message says "It is not known whether the agent read this". It is not sent again by itself, because an order that is done twice can do harm.
- **An order is done first, then marked as done.** So "arrived" means that nothing is left behind the wall: the runner ends what is there before it marks anything, also after it was killed. If the container program fails or hangs, nothing is marked.
- **At most 20 messages wait** for one agent. A Stop always gets through.
- **An answer that could not be sent** lies in the folder of the agent and goes out before its next work.
- **A message is no task.** If the agent should make something that lasts, it asks for a task, as any agent can. Then the work has an owner, a claim and a result.
- **A question of the agent about its task** goes the way that exists, to Today.

**The live work** is which tool runs, on what, and how it ended. The server holds the last 200 lines of a session in memory and writes them nowhere. The full log stays on the runner for 14 days. Rejected: every step as a fact. Nothing stored is ever deleted, and what a tool prints can hold anything.

## Pages

The owner saw a drawing on 29 December 2026 and said "Build it, Files later". The entry at the side is called **DeepAgent**, and so are the page and the way at the top.

- **DeepAgent:** a table with the agent, what it does now, its computer, and its tokens of today with the limit.
- **The page of an agent:** Stop at the top, and the tabs Inbox, Outbox, Overview, When it starts and Rights. The live work is folded below the inbox. The limits stand at the end of Rights and can only be read.
- **The space of an agent** is its folder. The handbook is its text. Tasks, Skills, Knowledge, Drafts and Journal lie in it.
- **Today** shows an agent that stopped by itself, with the reason and the computer.

If the bundle is taken back, its page goes and its agents stop. Their messages and work stay.

**Tasks are formal, messages are talk.** A task has an owner, a state and a result. A message has none of them, and never becomes a task by itself.

- **Inbox:** what people wrote to the agent, with what became of each.
- **Outbox:** what the agent wrote: its answers, and why it stopped. Each answer names the message that it is for. An agent writes to nobody by itself: if it needs a person, it asks in its task, which waits then.
- Both are the same stored messages, looked at from two sides, so there is nothing new to store. In the code `inbox` and `outbox` already name lists of tasks, so there it is `messages`.

**Where the numbers come from.** The runner tells its tokens and limits together with the live work, and the server holds them in memory. After a new start the page says that it does not know them until the runner tells again. The name of the computer comes from the login, so an agent cannot claim another one. The runner also tells when the tokens of the day have no room left. The agent then counts as stopped by itself, and goes on the next day without a word of a person.

**Knowledge for one agent** lies in `agents/NAME/tips/`. That agent gets it with every task, at once, and nobody else does. It has to be from a person or from the agent itself. A tip in the scope of a task stays as it is.

**Not in this change:**

- Files. They lie on the computer of the agent, and the server does not see them.
- How often a skill was used and how often its result was taken. Nothing records which skill a task followed, and the page shows no number that nobody counted.

## The cost

**Measured in the trial:** 0.003 USD for a small task with `deepseek-flash`, or 0.08 USD for a million tokens, because the model remembered nine of ten. So the limit of 5 million tokens is about 0.40 USD a day for such work. If nothing were remembered it would be 1.50 USD, and 6 USD if all of it were answers.

Prices of [DeepSeek](https://api-docs.deepseek.com/quick_start/pricing) on 28 December 2026, for the dearer hours. The example is invented: 2 million tokens in, nine of ten from its memory, and 40,000 out.

| Model | One such task |
| --- | --- |
| `deepseek-flash` | about 0.12 USD |
| `deepseek-v4-pro` | about 0.50 USD |

The limit counts tokens, because prices change. The page shows money only if the settings name a price.

## The trial that could stop it

**Done on 28 December 2026, and the bar was met:** `dsh` 10 of 10, Claude Code 10 of 10. The rule was:

Ten real tasks from an invented shop, each done by `dsh` and by Claude Code, in the same container and with the same time. The tasks, the marks and a limit for the cost are written before the first run, and the owner says yes to them. It goes on only if `dsh` does at least 8 of 10, and at most one fewer than Claude Code.

## Failed calls use no tokens

Until 29 December 2026 the scenario "The model gives no count" held for each call, also for one that the model refused with a fault of its own. In the first evening with the real model 21 of 201 calls failed, and 6.1 million tokens were counted that nobody may have used. A bad hour of the model could have stopped an agent that did little. The owner was asked whether failed calls shall stop counting, with a limit on failures in their place, and wrote on 29 December 2026: "Change the rule".

- **An answer that began** and breaks off still counts with all that was set aside.
- **100 failures in a day** end the work, about five times those of that evening. Without this limit nothing would end them.
- **A refused key or an account without money** ends the work at the first such answer, because waiting helps nobody. A person lets the agent go on. After "too many calls" it waits as long as the model asks, up to a minute. The owner said "yes to all" to both on 29 December 2026.
- **No network** is no failure of the model. Such calls wait, and do not use up the 100.
- **Not known:** whether DeepSeek takes money for a call that fails. Its pages on [errors](https://api-docs.deepseek.com/quick_start/error_codes/) and [prices](https://api-docs.deepseek.com/quick_start/pricing.md) do not say it, as read on 29 December 2026. So the count can be lower than the bill, and the page and the guide say so.

**What would reverse it:** a bill that shows tokens for failed calls.

## Proposed: one dsh, one session for each agent

The owner proposed this on 29 December 2026. It is not accepted and nothing of it is built.

```text
runner ── wall: dsh with our plugin ──┬── wall: helper of agent A ── folder of A
                                      └── wall: helper of agent B ── folder of B
```

- **One `dsh`** holds a session for each agent. **Our plugin** ties each session to its helper and its profile: the model, the tools and the skills.
- **A helper for each agent** runs its files and its shell, behind its own wall. `dsh` has this helper, `dsh-exec-host`, and lets a plugin decide how it starts. It is marked experimental.
- **Without helpers it is not safe.** In one process, each session can open the folder of every other one.
- **`dsh` stands behind a wall of its own**, without the folders of the agents. If a session loses its helper, `dsh` runs its tools in its own process. There they must find nothing.
- **Tools that run in `dsh` itself** are off, such as `run_code`, unless we have looked at them.
- **Stop** cancels the session and ends all behind the wall of its helper. The others go on.
- **Limits:** the proxy counts by the session that each call names.

**What it gives:** by the measured numbers, ten agents at once need about 0.85 GB in place of 2.5 GB, and a session begins in 0.1 s in place of 1.6 s. Agents that wait cost nothing today either, so one or two agents gain little.

**What it costs:** a fault in `dsh` stops all agents, and `dsh` holds the talks and logins of all of them.

**First step:** a trial with two agents. Neither may read the folder of the other, also after its helper was killed, and Stop of one leaves the other at work. If this fails, each agent keeps its own `dsh`.

## Later, if it is needed: a plugin inside dsh

It could turn a message into a change of course in the middle of a turn, and refuse single tools before they run. `dsh` has the places for both. It would run with the rights of the agent, so it is a help and never a wall. It is worth it if people often use "Stop and say this" and lose work by it.

## What would reverse it

See [D-the-wall-is-ours](../../decisions/D-the-wall-is-ours.md).

## Decided with the plan

The owner accepted both as proposed on 28 December 2026.

- **The network of an agent.** It is closed, except the model and the hosts that the computer names. Installing packages then needs their host. Rejected: all public hosts. It is easier, and an agent that was talked into something could send its folder anywhere.
- **Who may write to an agent.** Everyone with `work`. Each message can cost money, up to the limit of the day.
