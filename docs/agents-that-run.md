# Agents that run by themselves

An agent can work without a window that somebody keeps open. A small program of yours, the **runner**, starts it on a computer that you choose, gives it work, and stops it. DeepAgent is the agent that comes with Factkeep; [DeepAgent](deepagent.md) shows how to start admin in one click, and the advanced terminal way. This page explains how such an agent works, what holds it, and how to look after it.

**It works only on a Mac for now.** The wall is the one of macOS, and it costs money at the model provider: DeepSeek, unless the agent's model is another route. Without the wall, all your other agents work as before.

## The words

| Word | What it is |
| --- | --- |
| **Harness** | A program that runs agents and speaks the Agent Client Protocol, such as the DeepSeek Harness (`dsh`). It comes in a bundle. Factkeep has tried only `dsh`; another program that speaks the same protocol can come in a bundle too |
| **Runner** | `factkeep runner`, on the computer that runs agents. It claims work, starts the harness, renews the claim and stops what it started. The server never calls it: the runner opens every connection itself |
| **Wall** | The wall of macOS around one agent. It sees its own folder and the programs that it may read, and nothing else of the computer |
| **Proxy** | The small program outside the wall that carries all traffic of the agent. It allows only the model, its own space in Factkeep and the hosts that the computer or the agent's access names. It adds the key and the login, so the agent never holds either |
| **Access** | What an agent gets from the server: its model (the default model or a route), the keys and values it may use, and the hosts it may reach. A runner agent with no model in `runner.toml` asks for its access at each start. Settings → **Model & access** keeps them; the keys themselves live in Settings → **Access** → **Vault** |
| **Session** | The talk and the work folder of one agent on one runner. It stays between tasks and messages, and after a new start of the runner, as long as the harness remembers it |
| **Message** | What a person writes to the agent on its page. It is talk, not a task, and it lives below `sys/messages/` as `_message` |
| **Live work** | Which tool the agent uses now, on what, and how the last ones ended. The page shows it while it runs; the server keeps the last 200 steps in memory only, and the full log stays on the runner for 14 days |

## Turn it on

**In the desktop app,** open an agent's page and press **Start**: the app prepares the runner and starts it with defaults (5 million tokens a day) and asks only for a DeepSeek key if Vault has none. `factkeep runner setup` stays the advanced way in a terminal: it asks for privacy, the download and the daily limit, and [DeepAgent](deepagent.md#turn-it-on) shows the one-command path with a code in the page and one yes. [The guide of the DeepSeek Harness](../kits/dsh/README.md) has every line by hand.

In short, two people's words are needed before a harness runs:

1. **A person approves the version of the bundle.** `factkeep approve plugins/dsh --saw 1` decides nothing else, and only a person can do it.
2. **A person allows that version on the computer.** `factkeep runner allow plugins/dsh --saw 1` writes the bundle into `runner.toml` there. `factkeep runner allow` shows its harness, hosts and limits before you allow it. A new version needs a new yes on both sides.
3. **Install the harness** in the exact versions of the lock file that was approved, in a folder of its own. The runner compares that lock file before each start; if it is another one, no agent starts. The installed programs themselves are not compared, so only you should be able to write there.
4. **Log the agent in on that computer,** with `factkeep login --as agents/NAME`. Then write its settings below its bundle in `runner.toml`: its `harness`, the `programs` folders it may read and run, its `model`, `model_at`, the name of `key` in `env`, and `tokens_per_day`. The guide of the kit shows the file. Never name your home folder as a program folder: the runner refuses it. **Or give it access instead:** add the provider key in Settings → **Access** → **Vault**, put a model of that provider in a route under **Models** (or use the default model), and choose the model, the keys and the hosts on the agent's page under **Settings → Model & access**. Then `runner setup` asks no key for that agent and writes no `model`, `model_at` or key in `env`.
5. **Try the walls, then run.** `factkeep runner check` starts no agent and asks no model. It tries each wall and says for each whether it held. If one is open, no agent with a harness starts. Then start `factkeep runner` on that computer.

The settings of the computer decide the limits. A page can never widen them. `factkeep runner on agents/NAME` turns an agent on again after somebody at that computer turned it off.

## An agent's access instead of a key on the computer

A new setup can take the model and the keys from the server instead of writing them in `runner.toml`. Settings → **Access** has two pages: **Vault** keeps each key and value once (a model provider such as DeepSeek, Anthropic, OpenAI or OpenRouter; a service such as GitHub; a general secret or a plain value); **Models** keeps the default model and the routes, each with one door and one to eight models that it tries in order. What one agent uses is on its own page, under **Settings → Model & access**: its **Model** (the default model, another route, or none), its **Services & secrets** (each in its environment or only to its tools), and its **Hosts**.

**A provider key never reaches the agent.** Its model call goes to Factkeep's own router (`/router/anthropic/...` or `/router/openai/...`), which adds the provider key. The agent gets an agent token instead, which ends after seven days or when somebody removes its model or the route it uses. On the computer, the agent's `runner.toml` has no `model`, `model_at` or key in `env`: the runner asks the server for the agent's access at each start, with the computer's login. The proxy lets the model call through to the router and to the hosts of the agent, and still counts tokens against `tokens_per_day`. The old way, with `model`, `model_at` and a key in `runner.toml`, keeps working: such an agent calls its provider directly and asks for no access of the agent.

To open Claude Code or Codex with an agent in a window of your own, run `factkeep launch <agent> -- claude` (or `-- codex`), or press **Open Claude Code** on the agent's page and copy the command. It runs outside the wall and has no daily limit; the provider key still stays in Factkeep.

## What the wall and the proxy hold

- **Files:** the agent reads and writes its own folder, reads the folders of its own program and those of the system and Homebrew, and runs a program only from the folders that `programs` names. It cannot read your home folder, the settings of the runner, another agent's folder, a link out, the keychain, the clipboard, or the other apps. All that it starts stands behind the same wall.
- **Network:** all traffic goes through the proxy, on one port of that computer. The proxy answers only to a secret word that is new at each start. It refuses every host that `hosts` does not name, and every private or local address, also if an allowed name leads there. The agent reaches its own space over `/mcp` and no other route. Whoever may write to an allowed host can still send data there, so name only hosts that you trust with what the agent reads.
- **Keys:** the agent has none. With an agent's access, the model's provider key is added by Factkeep's router; otherwise, and always for the Factkeep login, the proxy adds it. Neither stands in a file, message, live work or log that the agent can read. Only you can read `runner.toml` on that computer; another program that runs as you can read it too.
- **What the model sees:** every page and file that the agent reads can go to DeepSeek, and the proxy passes only the model and the tools that run behind the wall. Calls do not ask you for permission: the harness gets a no, goes on, and the request is in the log. The agent can only propose; [approvals and mandates](mandates.md) decide what counts.
- **A wall is not a promise against everything.** The agent runs as you do, on your Mac, and one hole in macOS is enough to get out. It learns a little about the Mac, such as its name and model. For work that you do not trust, use a computer of its own. Apple calls `sandbox-exec` deprecated: a new macOS can end it, and then no such agent starts, or a Stop says that it is not proven.

`factkeep runner check` tries these walls from behind them: the files, ports, sockets, services and programs, the internet and its names, the proxy without its secret word, hosts that are not allowed, and a program that left. The runner does the same once after each start, before the first work.

## Limits that the agent cannot change

The computer holds these, not the page, and they are written in `runner.toml` there:

| What | Default or rule |
| --- | --- |
| Tokens for each day | `tokens_per_day` is needed. Without it the runner refuses the agent. The limit counts through a new start of the runner. Before each call the proxy sets aside the most that it could cost, and refuses a call that would go over the limit; a call that could use more than half of the day is refused |
| A model call that fails | No tokens are counted for a call that fails before an answer begins. After three failures in a row the next call waits, up to a minute. After 100 failed calls in one day the agent stops until the next day in UTC. A call that began and broke off counts all that was set aside |
| A refused key or an empty account | No further call goes out, and the agent stops until a person lets it go on |
| No network | No tokens are counted and it is no failed call, but further calls wait as after a failure |
| Memory and programs | `memory_mb` 2048 and `processes` 256, looked at once a second. Nothing holds the processors: the agent comes after your own programs |
| Disk | `disk_mb` 10240 for its folder, measured each minute; too much ends its session within two minutes. `free_mb` 5120 must stay free, or no agent starts |
| Time | `hours` for one task or one message, 4 if you write nothing, up to 24 |
| Starts | `per_day` 50 starts in a day in UTC for a script or an agent |
| In one folder | One agent, one folder, one session; `at_once` stays 1 for an agent with a harness |
| Messages that wait | At most 20 for one agent. A Stop always gets through |

When a limit stops an agent by itself, [Today](today.md) says why and names the computer. Messages wait until it may go on. A person can change a limit only on its computer, in `runner.toml`; an agent's access never widens them.

## A session, tasks and messages

**Nothing runs without work.** The harness starts only for a task or a message, and ends when neither waits, at the latest after ten minutes. A quiet day starts nothing and uses no token. What it wrote into its folder for work stays from one session to the next; the settings in its home folder are made anew at each start, except what the bundle keeps, such as the sessions. If the harness forgets a session, a new one begins in the same folder, and the page says that it forgot the talk before.

**A task runs from the claim to the result.** With `takes = "every task for it"`, the agent does each task that names it. The runner claims the task, renews the claim while the agent works, up to `hours`, and gives it back with the reason if the agent ends without a result. Its approved handbook and skills are written into its folder in the forms that the harness reads, at each start; a newer version that nobody approved is not. What the agent hands in is a proposal under its own name. After five sessions in a row without a result, the agent starts no more until a person looks.

**A message is talk, not a task.** A person with the role `work` or more writes to the agent on its page, in **Overview** or below **Inbox**. An answer stands in **Outbox** and names the message that it is for. A message that arrives during work waits until the turn ends; **Stop and say this** ends the turn, gives the message at once, and keeps the task with the agent. Two people who write at the same time are heard one after the other, each with who wrote it. A message never becomes a task by itself: for work that should have a result, give a task.

**A message is given at most once.** The runner marks it before it gives it. If the runner dies in between, the page says that it is not known whether the agent read it, and offers to send it again; it never sends it twice by itself. With no runner there, the message waits, and the page says when that runner was last seen. An agent never writes a message to another agent; ask for a task instead.

**A no is heard once.** When an agent with a harness starts for a task or a message, its first words name what a person refused of its work outside of a task since it was last told, with that person's words as a quote. A no does not start it, does not let it go on after a Stop, and does not stand among its messages.

**The server can be away.** A runner on another computer opens every connection itself, so that computer needs no open port. If the server cannot be reached while a task runs, the agent goes on until its claim ends; then it is stopped, because somebody else may have the task. Work without a claim, such as an answer to a message, ends after an hour without the server. When the runner is killed, its next start ends what was left, gives back what it held, and the task gets one result.

## Live work, Stop and the app

**Live work is not stored.** The page shows which tool the agent uses now and how the last ones ended, at most five seconds late. The server holds the last 200 steps of each agent in memory; that is gone when the server starts again. The full log stays on the computer of the runner for 14 days. The tokens of today and the limits come from the runner too: after the server starts again, the page says that they are not known yet until the runner tells them again, and names the computer from its login.

**Stop** ends the turn and everything behind the wall, also a program that a command started and left behind. The task is given back. The page says that it stopped only after the computer confirms that nothing is left; until then it says that it has not stopped yet and why. A Stop that cannot reach its computer says that it has not arrived, and until when the agent can go on at the most: until its claim ends for a task, or an hour for an answer to a message. **Turn off** does the same and starts no more until somebody at that computer types `factkeep runner on agents/NAME`. Only a person who may approve sees Turn off. `factkeep agent stop`, `factkeep agent go-on` and `factkeep agent off` do the same from the command line.

**A page for each agent.** Under **Members**, the page of an agent has **Overview**, **Inbox**, **Outbox**, **When it starts** and **Rights**. The limits stand at the end of Rights and can only be read there. Its space is its folder: its handbook, its tasks, skills, knowledge, drafts and journal. `factkeep agent say`, `factkeep agent talk` and `factkeep agent work` do the same from the command line. A page of a bundle may put a list of its agents into the app, such as **DeepAgent**; it brings no code for the browser, and its title is plain words. If the bundle is taken back, its page goes and its agents stop; their messages and work stay.

## What is not there yet

- **A runner on Linux or Windows.** The wall is the one of macOS. `factkeep runner check` says what is missing, and no agent with a harness starts there.
- **A virtual machine around the wall.** The wall shares the core of the system. For work that you do not trust, use a computer of its own.
- **Agents that write messages to each other.** They hand over tasks, as before.
- **Other harnesses that were tried.** Only the DeepSeek Harness. Another program that speaks the Agent Client Protocol can come in a bundle, but nobody has tried one here.
- **A page that widens a limit.** No page and no server can give an agent more memory, another host, another program or a longer day. Somebody at its computer changes `runner.toml`.
- **A daily limit for a window agent.** `factkeep launch <agent> -- claude` (or `-- codex`) opens the program with the agent’s model, keys and hosts, outside the wall. `tokens_per_day` does not count it. Provider keys still never go to it.
- **A known service added by Factkeep itself.** A service such as GitHub is given to an agent as an environment variable, or only to its tools; Factkeep does not add its header to the agent's calls in this version. A model provider's key is added by the router.

[Limits](limits.md#scripts-of-a-team) has the whole list, including what was not tried. [The guide of the DeepSeek Harness](../kits/dsh/README.md) has every setting and every line by hand, and [DeepAgent](deepagent.md) has the same from the app.
