# Design

## A bundle

A folder artifact at `<scope>/plugins/<name>`. An invented example, `shop/plugins/sales`:

```toml
name = "sales"
version = "0.1.0"
protocol = 1

[tools.lines]
about = "The sales of a month, one row for each product"
run = ["python3", "lines.py"]
reads = ["shop/orders"]
env = ["SHOP_DB"]

[tools.stock]
about = "What is left in the store"
run = ["python3", "stock.py"]
reads = ["shop/stock"]

[tools.report]
about = "Answers a question about sales with a short report"
agent = "agents/analyst"
instructions = "report.md"
first = ["lines", "stock"]

[triggers.price-moved]
on = "changed"
scope = "shop/prices"
ask = "report"
question = "What does the new price mean for this month?"

[triggers.each-morning]
on = "time"
at = "07:00"
ask = "report"
question = "What stands out since yesterday?"
```

| Field of a tool | What it says |
| --- | --- |
| `about` | What it answers. An agent chooses by this |
| `run` | A script and its words. Never a line for a shell |
| `agent`, `instructions` | Or an agent of the workspace, and a file of the bundle with what to do |
| `reads` | The scopes whose facts it gets. All must be inside what the bundle's scope may read |
| `first` | Tools of the same bundle that run before. Their answers are its inputs. At most 20, and no circle |
| `env` | The names of settings it needs, such as a password. The values stay on the computer of the runner |
| `time_limit` | Seconds, up to 900. Without it, 60 for a script and 900 for an agent |

Exactly one of `run` and `agent` is given.

## A question

`factkeep query shop/plugins/sales/report "Which tea sold best in May?"`

1. The newest **approved** version of the bundle is fixed, for all parts of this question.
2. One commit makes a task for each tool in `first`, and one that comes after them. This is the fan-out we have.
3. The runner claims each task that is ready, runs it, and pushes the answer.
4. The command waits for the last answer and prints it. `--no-wait` gives the key at once.

Over MCP it is one new tool, `query`. Without a name it lists the tools of the workspace with their `about`. The descriptions of our MCP tools take 9,997 of the 10,000 characters allowed, so other words must first become shorter. The limit stays.

The word `ask` is taken: it asks a person.

## A script

It gets one JSON request on its input and gives one JSON answer, as [[D-plugin-standard]] says.

```json
{"protocol": 1, "tool": "lines", "question": "Which tea sold best in May?",
 "event": null, "facts": [{"key": "shop/orders/may", "version": 3, "value": {"number": 1240}}], "inputs": []}
```

```json
{"protocol": 1, "report": "| Tea | Sold |\n| - | - |\n| Green | 410 |",
 "facts": [{"name": "may-green", "value": {"number": 410}, "rests_on": ["shop/orders/may"]}]}
```

- **It gets no key and no address of the server.** It sees the facts in `reads`, and nothing else from us.
- **It starts in an empty folder of its own** beside the unpacked bundle, with a clean environment: `PATH`, a home that is that folder, and the names in `env`.
- **At most 1 MB comes back.** Too much, too late, a wrong shape or a fact that rests on something it was not given: the answer is refused whole, and the task says why, with the last 2,000 letters of its error output. Values of `env` are removed from these letters first.
- **Its facts go below `<scope>/plugins/<name>/answers/`.** A tool cannot write over the facts of others.

## An agent tool

Its task is for the named agent, with the instructions of the bundle, the question, and the answers of the tools in `first`. Any instance of the agent can claim it, as today.

If the runner is told how to start that agent, it does so when a task waits, and at no other time. So nothing runs and nothing is paid until someone asks. The agent logs in under its own name, not under that of the runner.

## The runner

`factkeep runner` is logged in as an agent of its own, and reads one file on its computer:

```toml
at_once = 4

[bundles."shop/plugins/sales"]
sha256 = "the exact version that may run here"
env = { SHOP_DB = "file:/srv/shop.db" }

[agents."agents/analyst"]
start = ["claude", "-p", "Follow TASK.md"]
at_once = 1
per_day = 50
```

**Two people's words are needed before code runs.** The approval in the web app says that a bundle is right. The entry in this file says that it may run on this computer. Without the second, whoever may approve on the server could run anything on the computer of someone else. `factkeep runner allow shop/plugins/sales` shows what changed in the bundle and writes the entry. After a new version is approved, the runner goes on with nothing of that bundle until it is allowed again, and says so.

If the runner dies, its claims end by themselves and another takes them. A question therefore can run twice, and only one answer is kept.

### What part 1 made exact

- **A word in `run` that is the path of a file in the bundle** becomes its full path, because the script starts in another folder. If the program itself is such a file, it may run.
- **`reads` lies inside the scope of the bundle.** `shop/plugins/sales` can read `shop` and below. A bundle for the whole workspace can read all but `sys/`. A tool never gets facts of its own bundle, or facts that are `wrong` or `superseded`. At most 1,000 facts are given.
- **Each question has its own place** below `answers/`, so two questions never write over each other. An answer names the version of the bundle in its task and does not rest on it. Else each proposal of a new version would make all old answers stale.
- **A fact without a source in the request**, such as one that the script read from its database, is `observed`. One that rests on given facts is `derived`.
- **The settings also name the store and the workspace** that they are for. A runner with a login for another one refuses them, because the same name is another bundle there. `runner allow` writes both lines.
- **Only the runner's own call takes a question.** `inbox` and `claim` do not offer it to agents.
- **A failure drops the task at once**, with the reason. Another runner does not try again, because the same script would fail again. A runner that dies is not a failure.
- **A small guard stands between the runner and a script.** It holds a pipe from the runner. When that closes, it ends the script and all that it started: at the time limit, by Ctrl-C, and if the runner is killed. It is `factkeep` itself, so there is no new crate.
- **A setting is found as it is, as JSON writes it, and by each longer line of it.** One that the script changed first, such as into base64, is not found.

### What part 2 made exact

- **One version, one commit.** All tools before the one that was asked, also those before them, get their tasks at once, with the same version. A tool that two others need runs once.
- **A failure ends all that comes after it,** in the same commit, and each task names the tool that failed first and its reason. The same holds if a person drops one. A tool beside it that needs nothing of it still runs, and its answer is kept.
- **A script can come after others too.** It gets each earlier answer in `inputs`, with its report and its facts.
- **The program of an agent stands only in `runner.toml`.** `start` is used word for word. A path that is not whole is refused, because the agent starts in a folder with files of others.
- **An agent gets the same two locks as a script:** the approved version, looked at in the commit of the claim, and the exact files in `runner.toml`. The entry for its program is the third.
- **It works with its own login on that computer,** from `factkeep login --as`. The login of the runner is never used for it, nor a key in the environment of the runner. With it, the agent reads the workspace, proposes and takes tasks. It approves nothing, and while it holds the question it writes only at the place of the answer.
- **Its environment is that of the runner without `FACTKEEP_…`** and without the session of who started the runner. A clean one, as for a script, would take its own settings from it. It is no wall: an agent can read what its user can read.
- **Its folder is that of `factkeep pull`.** `TASK.md` has only our words, `instructions.md` is from the bundle, `question.md` holds the question with each line quoted, and `inputs/` has the facts and the earlier answers. `claim` over MCP gives the same parts in fields of their own.
- **No settings for an agent tool.** The agent hands in by itself, so nobody could take the values out. `env` with `agent` is refused.
- **An answer has one place.** A question cannot be ended without a document in Markdown there.
- **It ends, or it is ended.** If the program ends and still holds the task, the runner drops it with the reason. Its last words go only to the terminal of the runner, because they can hold what it read there. If it asked a person, the question waits, and the agent starts again after the answer.
- **Giving a question back ends it,** also without `--drop`. Else the same agent would start again and again, and cost each time.
- **The starts of a day are kept in the settings folder** and counted before the claim, so a new start of the runner forgets nothing.

## Triggers

| `on` | Happens when | The event |
| --- | --- | --- |
| `changed` | A fact in `scope` gets a new version | Key and version |
| `approved` | A person approves something in `scope` | Key and version |
| `time` | It is `at` this time, UTC | The day |

The runner looks at what changed since the last commit it handled, by the call we have. It keeps that number in the workspace, so a new runner goes on from there. An event is the reason of the task, so two runners make one task.

An event from outside is one command: `factkeep query TOOL "…" --event change-41`. The same event is answered once.

**What stops a trigger:**

| Danger | Rule |
| --- | --- |
| It starts itself | Changes below `plugins/`, and those that a tool of the same bundle made, start nothing |
| Two bundles start each other | A question that comes from the work of a task is one deeper than it, and the depth ends at 10 |
| A big import | At most 100 questions a day for each trigger, or `per_day`. Then one note in the inbox of people, and no more that day |
| It keeps failing | After five failures or refusals in a row it stops, until a person approves the bundle again |
| The runner was off | Of a `time`, only the newest missed one is asked. Of changes, only the newest version of each fact |

### What part 3 made exact

- **The runner asks, under its own name and with its own rights.** `asked_by` of the question is the login of the runner, which is `work` at most: it proposes, and it approves nothing. Nobody else's rights are used, also not those of who approved the bundle. The server starts nothing by itself. With no runner, no trigger asks.
- **A trigger needs the same two locks as a script:** the newest approved version, looked at in the commit of the question, and exactly these files in `runner.toml`. `runner allow` shows each trigger with its question, its scope and its limit before a person allows it.
- **How far a trigger is stands in one fact for each bundle,** below `sys/triggers/`. It is written in the same commit as the questions and expects the version that was read. The key of a question also follows from the bundle, the tool, the trigger and the event. So each of the two alone keeps an event from asking twice.
- **A reason that begins like that of an event is refused** when anyone else asks for a task. Else an agent could take the place of a question before its event comes.
- **It counts from the approval.** What happened before the bundle was approved, or while it was stopped or taken back, asks nothing. This also holds for a new version: changes that no runner saw before that approval ask nothing.
- **To approve the same version again starts a stopped trigger,** so for a bundle that is written as a new decision. The count of the day goes on, because it is there for the cost.
- **Where a change comes from** is known if a task gave it. The nearest question above that task decides: if it is of the same bundle, the change starts nothing. An agent that writes without naming its claim is taken to do so for what it worked on in the last day. So neither its own work nor the depth can be hidden by leaving the claim out.
- **An approval is an act of a person,** so the depth begins again there. An approval of what a tool of the bundle made still starts nothing.
- **A failure** is a question that was dropped or whose answer a person refused. Those still open do not count. If many events come at once, their questions are all asked before the first can fail.
- **A person hears of each stop once,** as a task in the inbox that waits and is for the person who approved the bundle: once for each day with too many, once for each day with a chain that is too deep, and once for each approval with too many failures. No agent gets it as work. A person drops it when it is read.
- **The rest of a day with too many events is not asked later.** The first ones are asked, in the order in which they came.
- **The event is data.** A script gets it in `event`, beside `question`. An agent gets it in `question.md`, with each line quoted, and never in `TASK.md`. The name of an event from outside is one line of at most 200 characters. It goes into no key and no command line.
- **An event from outside belongs to one tool.** The same name for another tool is another question. The same name again gives the first question, also if the words differ, if a newer version was approved, or if it failed.

## Text that gives orders

A question, a fact and an answer of a script are text to read. An agent gets them in files of their own, apart from the instructions, as a routine does with text from outside. This lowers the risk and does not remove it.

## What people see

A page "Plugins" with each bundle, its tools and triggers, its last answers and failures, why it stopped, and whether a runner that may run it has been seen. The bundle is approved there, with the difference to the version before.

### What part 4 made exact

- **A runner does not say that it is there.** The page shows who took a question to a script last, or asked one for a trigger, and when. Only a runner does either. One that waits for its first question is not seen, so the page says "No runner took a question of this version yet", and not that none is on.
- **Up to two versions are shown:** the approved one, and a newer one. The one that waits stands first, because it is what a person came for. Each file says whether it is new, changed, the same or gone, and opens in the page with the changes marked.
- **The page only reads.** It works out again why a trigger stopped, with the same pure rule that stops it. So the page and the rule cannot differ.
- **The numbers count questions, not runs of scripts.** What ran first for an agent is a part of its question.
- **`factkeep plugin test` asks no person,** so it says first that it runs code that nobody approved, with the command of each script. It opens no store and reads no login. It uses the same code as the runner to unpack, start, end and check a script, so what passes there is not refused later for its form.
- **It checks what a runner cannot:** the same request twice, each trigger, an unknown field, an order in the question and in the facts, and a `protocol` that does not exist.
- **No flag to leave the warning out.** A program that starts it often sees the warning on its error output, and can read the result as JSON.

## Looked at instead

- **Run scripts in the server.** Simpler to start. Then a fault in one script can read every workspace on that server, so accounts are no longer separate. Refused.
- **Tools as MCP servers.** Agents can use those today beside ours. They leave no history, no approval and no triggers here. A script can call one.
- **WebAssembly as a wall.** Most scripts that people have would not run in it. It can be added later as one more way to run.
- **A program that stays running for each tool.** Faster for many small questions. First measure what a start costs.
- **A language for joining steps.** `first` and an agent are enough for "gather, then report". [[D-links-are-the-pipeline]] holds.
- **Keeping an answer and giving it again.** Useful, but someone must say how old an answer may be. Look again when the same question is asked often.

## What would reverse it

- In a trial, agents with a bundle give no more right answers than agents that write their own script, for the same money. Then keep the triggers and drop agent tools.
- Starting a program takes most of the time in real use. Then keep it running.
