# Agents with the DeepSeek Harness

A bundle that runs an agent by itself, in a container on your computer. It takes a question to a tool, works on it alone, and hands in a proposal. The agent sees one folder and no key, and reaches only the model, its space in Factkeep, and the hosts that you name.

## Who it is for

A team that asks an agent the same kind of question again and again, such as a page for the owner each week, and wants the answer without a person beside it.

## When not to use it

- **The pages must not leave your computer.** What the agent reads goes to the model of DeepSeek.
- **You do not trust the work at all.** A container shares its core with the computer. Use a computer of its own.
- **You have no program for containers,** or the computer runs Windows.
- **A program can answer.** A script costs nothing and says the same each time.

## Start

You need a server with a space, a bundle with a tool that an agent answers, such as [the shop plugin](../shop-plugin/README.md), Docker or OrbStack, and a key of DeepSeek. This costs money, so none of it is tried by our tests.

### 1. Bring the bundle, and say yes twice

One agent hands the folder `dsh` in. A person approves it, and a person of this computer allows it here:

```sh
factkeep artifact put plugins/dsh dsh
factkeep approve plugins/dsh --saw 1
factkeep runner allow plugins/dsh --saw 1
```

### 2. Build the two images

The first is the harness. The second is Factkeep itself for Linux, built from the folder of its source: the proxy runs in it. Each command prints a name that begins with `sha256:`.

```sh
docker build -q -f dsh/Containerfile dsh
docker build -q -f deploy/Containerfile .
```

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
image = "sha256:..."
proxy = "sha256:..."
model = "deepseek-flash"
model_at = "https://api.deepseek.com/anthropic"
key = "DEEPSEEK_KEY"
tokens_per_day = 5_000_000
END
```

| If you want another | Write | Without it |
| --- | --- | --- |
| Hosts that it may reach, by their exact names | `hosts = ["registry.npmjs.org"]` | none |
| Processors, memory, processes | `processors`, `memory_mb`, `processes` | 2, 2048, 256 |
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
- **Another program for agents** works too, if it speaks the Agent Client Protocol over its input and output. Copy this folder, and change `Containerfile` and `run`. `[pages.agents]` in `plugin.toml` names its page in the app.
- **What stays between two sessions** is the folder of the work, and in the home folder only what `keeps` in `plugin.toml` names. All else in the home folder is empty at each start, so one bad session cannot change the settings of the next.
- **A new version of `dsh`** is a new `package.json` with its lock file. That is a new version of the bundle, so both people say yes again.
- **What it did** lies in the folder `boxes` beside your settings: `logs` with each session of the last 14 days, and `state/calls.jsonl` for each call and its tokens. No key stands there.
