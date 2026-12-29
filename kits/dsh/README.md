# Agents with the DeepSeek Harness

A bundle that runs an agent by itself, behind a wall on your Mac. It takes a question to a tool, works on it alone, and hands in a proposal. The agent sees one folder and no key, and reaches only the model, its space in Factkeep, and the hosts that you name.

## Who it is for

A team that asks an agent the same kind of question again and again, such as a page for the owner each week, and wants the answer without a person beside it.

## When not to use it

- **The pages must not leave your computer.** What the agent reads goes to the model of DeepSeek.
- **You do not trust the work at all.** The agent runs on your Mac as you do, and one hole in macOS would be enough to get out. Use a computer of its own.
- **The computer is not a Mac.** The wall is the one of macOS. On Linux and Windows no such agent starts for now.
- **A program can answer.** A script costs nothing and says the same each time.

## Start

You need a server with a space, a bundle with a tool that an agent answers, such as [the shop plugin](../shop-plugin/README.md), a Mac with Node, and a key of DeepSeek. This costs money, so none of it is tried by our tests.

### 1. Bring the bundle, and say yes twice

One agent hands the folder `dsh` in. A person approves it, and a person of this computer allows it here:

```sh
factkeep artifact put plugins/dsh dsh
factkeep approve plugins/dsh --saw 1
factkeep runner allow plugins/dsh --saw 1
```

### 2. Install the harness

Put it into a folder that holds nothing else, in exactly the versions of the lock file that was approved:

```sh
mkdir -p ~/agents/dsh
cp dsh/package.json dsh/package-lock.json ~/agents/dsh
npm ci --prefix ~/agents/dsh
```

The runner compares that lock file before each start. If it is another one, no agent starts. It does not read the installed programs again, so nobody but you should be able to write there.

### 3. Name the agent, its limits and the key

Log the agent in. Then write this to the end of the file that `factkeep runner allow` named, right below the lines of `plugins/dsh`, with your own values. Only you may read the file, because the key is in it.

```sh
factkeep login --as agents/analyst
```

```sh
cat >> runner.toml <<'END'
env = { DEEPSEEK_KEY = "..." }

[agents."agents/analyst"]
harness = "plugins/dsh"
programs = ["/the/folder/of/dsh", "/the/folder/of/node"]
model = "deepseek-flash"
model_at = "https://api.deepseek.com/anthropic"
key = "DEEPSEEK_KEY"
tokens_per_day = 5_000_000
END
```

`programs` names the folders that the agent may read and run, by their whole paths, and the one of the harness first. Node from Homebrew needs no folder. Never name your home folder: the runner refuses it.

| If you want another | Write | Without it |
| --- | --- | --- |
| Hosts that it may reach, by their exact names | `hosts = ["registry.npmjs.org"]` | none |
| Memory, processes | `memory_mb`, `processes` | 2048, 256 |
| Size of its folder | `disk_mb` | 10240 |
| Room that must stay free on the disk of this computer | `free_mb` | 5120 |
| Tasks beside the questions to tools | `takes = "every task for it"` | it does no tasks |
| Hours for one task or one message | `hours` | 4 |
| Starts in a day | `per_day` | 50 |

**Whoever may write to a host can send data there.** Name only hosts that you would trust with what the agent reads. The host of the model is refused there: past the proxy, nobody would count its tokens.

### 4. Try the walls, then run

```sh
factkeep runner check
factkeep runner
```

The check starts no agent and asks no model. It says for each wall what it tried and whether that held. If one is open, no agent starts.

### 5. Look after them in the app

Once the bundle is approved, **DeepAgent** stands at the side of the app. An agent stands there if its approved `agent.toml` says `runs = "plugins/dsh"`.

| Where | What |
| --- | --- |
| DeepAgent | Each agent: what it does now, on which computer, and its tokens of today |
| Inbox, Outbox | What people wrote to it, and what it wrote. A message never becomes a task by itself |
| Its space | Its folder: the handbook, and in it its tasks, skills, knowledge, drafts and journal |
| Today | An agent that stopped by itself, and why |

The limits can only be read there. They stand in the file on its computer. If a person takes the approval back, the page goes, and its agents stop.

## Use your own

- **What the agent does** stands in the `instructions` of its tool, not here. A person approves them with that bundle.
- **Another program for agents** works too, if it speaks the Agent Client Protocol over its input and output. Copy this folder, and change the lock file, `run` and `[harness.env]`. In `env`, `{proxy}` is the address of the proxy and `{home}` the home folder of the agent. `[pages.agents]` in `plugin.toml` names its page in the app.
- **A program of one file** needs no `package-lock.json`. Name a lock file that ends with `.sha256`, and write it with `shasum -a 256`. `run` must start a program of that list, by its bare name. The runner then compares the programs themselves before each start.
- **More than the tools of the space** goes only to `agents/admin`: `calls` in `[harness]` names what it asks for, such as `calls = ["waiting", "tasks"]`. Another agent with the same bundle does not get them. No call approves, refuses or gives a right. `page.trash` takes a page away for everybody, until somebody brings it back from the trash. A page that a person approved stays until a person says yes in Today, unless a mandate allows it there.
- **What stays between two sessions** is the folder of the work, and in the home folder only what `keeps` in `plugin.toml` names. All else in the home folder is empty at each start, so one bad session cannot change the settings of the next.
- **A new version of `dsh`** is a new `package.json` with its lock file. That is a new version of the bundle, so both people say yes again, and you install it again.
- **What it did** lies in the folder `boxes` beside your settings: `logs` with each session of the last 14 days, and `state/calls.jsonl` for each call and its tokens. No key stands there.
