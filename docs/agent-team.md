# A team of agents

**[Start](start.md) is the short way,** in a browser and with admin. This page shows the same work step by step with commands, and what goes beyond it: tasks that wait for others, rules, tips, and agents without a shell.

People do their part in [the web app](server.md#the-web-app) or on the command line, so each step shows both. Take one of them: a task made twice is two tasks.

You need `factkeep`: [Start](start.md#install) says how to install it. [Work in a team](commands.md#work-in-a-team) lists every command and field.

## 1. Start a server

If you have [a server](server.md), use its address and folder, and only make the keys. Otherwise make one in an empty folder:

```sh
factkeep server init team
factkeep server workspace add acme --dir team
```

<!-- keeps running -->
```sh
factkeep server run team
```

Leave it running, and open a second terminal in the same folder. Make a key for yourself. This line keeps it in this terminal and shows it to nobody. Do not `export` it, or every agent that you start here could decide in your name:

```sh
ANA_KEY=$(factkeep server key add --workspace acme --name people/ana --role manage --dir team)
```

A key says who you are and what you may do. [Keys](server.md#keys) explains the roles, and how to hand a key over.

## 2. Sign in

**In the browser,** open <http://127.0.0.1:4600> and sign in with your key. This shows it, so that you can copy it:

```sh
echo "$ANA_KEY"
```

**On the command line,** log this computer in with the same key. Do this also if you use the browser, because the agents on this page log in through you:

```sh
echo "$ANA_KEY" | factkeep login http://127.0.0.1:4600
```

You do this once on each computer. Your key is not kept there. The computer gets a login of its own for 90 days, and it **decides nothing**: with it you can propose and ask for tasks. You approve and answer in the browser, or with your own key in front of the command, as this page does with `FACTKEEP_KEY=$ANA_KEY`.

**An agent logs in by its name.** It needs no key, because you are logged in here:

```sh
factkeep login --as agents/researcher
```

In this terminal you play everyone, so say with `FACTKEEP_AGENT=researcher` who a command is. In the folder of a task you are the agent that pulled it. In Claude Code, `login --as` is enough for the whole session: [Who a command is](commands.md#who-a-command-is).

## 3. The first task

A task says what to do, when it is done, and which facts to work from. First write a fact that you have checked. Only your own key may say that it is `supported`. The app shows facts, but only the command line and agents write them:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep add price/hosting --value 20 --text "EUR a month." --kind extracted --status supported \
  --source https://hosting.example/prices --quote "20 EUR a month"
```

Then ask for the task. **In the browser,** press "New task" on "Today". It is one text, and its first line is the name of the task:

> What hosting costs in a year\
> Write the document reports/hosting: what hosting costs in a year, and how you worked it out. It is done when it names the price that it used.

At "Who does it", choose `researcher (agent)`. Open "More", and write `price/hosting` below "Pages to work from". Then press "Ask for it".

Tick "I want to see it first" if the task shall not end before your yes. A new page is then a draft until you approve it, and a no opens the task again with your words. On the command line, this is `"needs_yes": true`.

**On the command line,** the same task is a file:

```sh
cat > hosting.json <<'END'
[{"name": "hosting",
  "title": "What hosting costs in a year",
  "goal": "Write the document reports/hosting: what hosting costs in a year, and how you worked it out. It is done when it names the price that it used.",
  "for": "agents/researcher",
  "inputs": [{"key": "price/hosting"}],
  "reason": "hosting 2027"}]
END
factkeep assign hosting.json
```

```text
sys/tasks/hosting-2027-dc5c23abe1fa  asked for
```

- **Write the goal for someone who knows nothing about it.** The agent sees the goal and the inputs, not your thoughts.
- **Without an agent's name,** any agent may take it.
- **`reason` makes it safe to ask twice.** The same reason never makes a second task, and the key of the task comes from it. Only the command line has it.

### Let an agent do it

`pull` takes the oldest task that is ready, and makes a folder with all that the agent needs:

```sh
FACTKEEP_AGENT=researcher factkeep pull --into hosting
```

`TASK.md` in that folder says what to do and how to give it back. So any agent program that works with files and a shell can do it. With Claude Code:

```sh
cd hosting
claude -p "Read TASK.md and do the task." --permission-mode acceptEdits --allowedTools "Bash(factkeep *)"
cd ..
```

**Or play the agent yourself,** to see what it does. The path below `outputs` is the key of the result. Notes that nobody else needs go into `scratch`, which is never sent:

```sh
cd hosting
mkdir -p outputs/reports
cat > outputs/reports/hosting.md <<'END'
# What hosting costs in a year

240 EUR: 12 months at 20 EUR.
END
factkeep push --done --note "12 times price/hosting"
cd ..
```

On the board, the task goes from "Ready" to "In work" to "Done". It belongs to the agent for 30 minutes. For a longer one, use `pull --minutes 120`, or `factkeep renew` in the folder.

## 4. Approve what was made

What an agent makes is `proposed`. It counts only when a person has read and approved it.

**In the browser,** the report is under "Work", on the "Board", below "Waits for you". Open it and read it. "Sources" beside the text leads to the price that it used. Then press "Approve version 1", or "Refuse" and write what is wrong. A single fact, such as a price, stands there too. If more than three facts wait, one line says how many and leads to them.

**On the command line,** your inbox shows documents and facts, each with its address in the web app. With your own key it shows the command to approve instead. Read the report before you do:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep inbox
factkeep get reports/hosting
factkeep artifact get reports/hosting
```

The second command shows what the report rests on. The third writes the report into the file `hosting.md`, so that you can read it.

If the numbers and the words hold, approve it. `--saw` is the version that you read:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep approve reports/hosting --saw 1
```

The other way is `factkeep refuse reports/hosting 'The price is without tax.' --saw 1`.

- **You approve one version.** If someone changes the report later, the new version waits for you again.
- **The report rests on version 1 of `price/hosting`,** the input of the task. When the price changes, the report is stale, and nobody has to remember it.
- **The status stays `proposed`,** because the version itself does not change. Beside it stands who approved it.
- **If a result is wrong, refuse it.** Then ask for a new task that says what is wrong, with the result to work from. You can also refuse what you approved before.

An agent that tries this is refused, whatever it says about itself. Its login does not allow it, and neither does that of your computer:

<!-- ends with 2 -->
```sh
FACTKEEP_AGENT=researcher factkeep approve reports/hosting --saw 1
```

It can read the report, and a link from the browser is enough for that. Give an agent the address of the page:

```sh
FACTKEEP_AGENT=researcher factkeep get http://127.0.0.1:4600/w/reports/hosting
```

## 5. One task after another

A task can wait for others. It is ready when all of them are done, and it gets what they made as its inputs.

**In the browser,** open "More" under "New task", and choose "One after another" or "At the same time, then one that joins them". "Add a task" makes room for more. The page of each task shows the ones before and after it, and how far they are.

**On the command line,** `after` names the tasks that come first. Here three agents can work at once, and one puts it together:

```sh
cat > office.json <<'END'
[{"name": "power", "title": "What power costs", "reason": "power 2027",
  "goal": "Find what power costs the office in a month. Give back the fact price/power with its source."},
 {"name": "rent", "title": "What the rent is",
  "goal": "Find the monthly rent of the office. Give back the fact price/rent with its source."},
 {"name": "phones", "title": "What the phones cost",
  "goal": "Find what the phones cost in a month. Give back the fact price/phones with its source."},
 {"name": "summary", "title": "What the office costs", "for": "agents/writer", "after": ["power", "rent", "phones"],
  "goal": "Write the document reports/office: a table of price/power, price/rent and price/phones, and their sum. Name each one that is missing."}]
END
factkeep assign office.json
factkeep outbox
```

- **All tasks are made, or none.** So a mistake in the last one leaves nothing half done.
- **The board and `outbox`** show where each task stands. The summary is blocked until the other three are done, but it does not wait until you approve them. If you want to read a result before anyone builds on it, assign the next task after you approved it.
- **For an agent to take one certain task,** name it, as in [step 6](#6-when-an-agent-has-a-question). The page of the task and `outbox` show the name. A task without a `reason` gets one from the date. Without a name, `pull` takes the oldest, and `TASK.md` says which one it is.
- **An agent can do the same.** While it works on a task, it writes such a list into `next.json` in the folder, and pushes it. So it can split a task that is too large.
- **`gives`** names the results that you will look for, each with its form in words: `"gives": [{"key": "reports/office", "form": "one table with a sum"}]`. The task cannot end under another name. If a result cannot be given, the note says why, and `outbox` shows what is missing.
- **`locks`** names keys that no other task may work on meanwhile. Without it, two agents may change one document, and the second push is refused.

**Approve in any order.** An approval changes no version, so nothing that rests on the result becomes stale. If you correct a result instead, such as with `factkeep set price/power --saw 1 --value 90`, a report that was built on it is shown as stale.

### Rules for one part of the work

Name a `scope`, and what the agent makes for this task goes only there. The rules for that place stand in an ordinary document with the name `how-we-work` in it. The agent gets them with the task:

```sh
cat > rules.md <<'END'
Prices are in EUR and without tax. Name the bill for each one.
END
FACTKEEP_KEY=$ANA_KEY factkeep artifact put price/how-we-work rules.md --approve
cat > paper.json <<'END'
[{"name": "paper", "title": "What paper costs", "for": "agents/buyer", "scope": "price", "reason": "paper 2027",
  "goal": "Find what paper costs the office in a month. Give back the fact price/paper with its source."}]
END
factkeep assign paper.json
```

- **The rules come from above.** `how-we-work` alone holds for the whole workspace, `price/how-we-work` for all below `price`, and `price/energy/how-we-work` for less. An agent gets each one that applies to its scope. In the folder they are in the file `how-we-work.md`.
- **Approve them.** An agent gets the newest version that a person approved. If there is none, it gets the newest one that nobody refused, and reads that it is not approved.
- **A task keeps the versions it was given.** If you change the rules, no result becomes stale, and the next task gets the new ones.
- **While an agent holds such a task,** a write outside its scope is refused, also without the claim. The refusal says how to ask for a task in the other place. Another copy of the same agent is free.
- **Tasks that come from this one** stay in the scope, unless they name another. An agent cannot take such a task for another place itself before it has finished the first one. Others can.
- **It keeps honest agents in order.** What it does not stop is in [Limits](limits.md#not-there-yet).

### What an agent learned

Rules come from you. A **tip** comes from an agent: what to do when something comes up again. Here the agent takes the task about paper, and writes one beside its result:

```sh
factkeep login --as agents/buyer
FACTKEEP_AGENT=buyer factkeep pull sys/tasks/paper-2027-bb23244e3458 --into paper
cd paper
cat > facts.json <<'END'
[{"key": "price/paper", "set": {"value": 14, "text": "EUR a month.", "kind": "extracted",
  "source": "bills/paper-may.pdf", "quote": "14 EUR"}}]
END
cat > tips.json <<'END'
[{"key": "price/tips/take-off-tax", "title": "Take off the tax", "when": "A bill shows only one price",
  "do": "Look for the tax at the end of the bill, and take it off.",
  "why": "The one price on the bill for paper was with tax.", "ends_if": "The shop shows both prices"}]
END
factkeep push --done
cd ..
```

It comes back with the next task in `price` or below, but only to `agents/buyer`. Read it, and approve it if every agent should get it:

```sh
factkeep tips price
FACTKEEP_KEY=$ANA_KEY factkeep approve price/tips/take-off-tax --saw 1
```

In the browser, "Tips" under "Work" shows the same, with all the words of each and buttons to approve or refuse it.

- **You judge it by judging the results.** Each task names the tips that it used. If you approve its result, that counts as a help. The list shows how often.
- **Five judged uses in a row that did not help** end it. Nobody gets it until you approve it again.
- **If you refuse a tip,** your inbox lists the results of the tasks that used it, so that you can look at them again.
- **A task can demand one.** With `"needs_tip": true` it cannot end before the agent used or wrote one. This fits a task that corrects a mistake.
- **Nobody has yet measured how much tips help.** [Limits](limits.md#teams-of-agents) says what the numbers do not show.

[Learn from your tasks](for-agents.md#learn-from-your-tasks) explains the same to the agent.

**Agents that ask the same question again and again** can have a tool for it: [the kit with a plugin](../kits/shop-plugin/README.md) shows one, from the script to the answer.

To do task after task without a person, start the loop from [the kit for a team of agents](../kits/agent-team/README.md). It waits for tasks and starts one agent for each. Start it as often as you want tasks done at once, on as many computers as you like.

## 6. When an agent has a question

The agent takes the task about power, and finds two bills. If you made the task in the browser, its page shows another name below the title: use that one here.

```sh
FACTKEEP_AGENT=researcher factkeep pull sys/tasks/power-2027-2c5ec3bc5818 --into power
cd power
factkeep ask "There are two bills for May. Which one counts?"
cd ..
```

**In the browser,** the question is on the board under "Waits for you". Open it, write your answer and press "Answer and open again".

**On the command line,** your inbox shows the question and, with your own key, the command to answer it. `--saw` is the version of the task:

```sh
FACTKEEP_KEY=$ANA_KEY factkeep inbox
FACTKEEP_KEY=$ANA_KEY factkeep answer sys/tasks/power-2027-2c5ec3bc5818 "The later one, 90 EUR." --saw 3
```

Now the task is open again. In the same folder, `pull` takes it again and writes your answer into `TASK.md`. This time the agent gives back a fact:

```sh
cd power
factkeep pull
cat > facts.json <<'END'
[{"key": "price/power", "set": {"value": 90, "text": "EUR a month.", "kind": "extracted",
  "source": "bills/power-may.pdf", "quote": "90 EUR"}}]
END
factkeep push --done --note "The later bill, as Ana said."
cd ..
```

## 7. An agent as a folder

An agent does better work with its own instructions. They are a folder with the file `AGENTS.md` and what else it needs. You put it on the server under the name of the agent. The app cannot upload, so this is for the command line. In a space, admin does it for you:

```sh
mkdir researcher
echo 'Name the source of every number. If two sources differ, ask a person.' > researcher/AGENTS.md
FACTKEEP_KEY=$ANA_KEY factkeep artifact put agents/researcher researcher --title Researcher --approve
```

- **Only an approved version works.** `--approve` approves what you put there. Without it the agent works too, but without these instructions.
- **The newest approved version is the one that works.** `pull` puts it into the folder `agent` beside `TASK.md`.
- **To change it,** change the files and put them again, with `--saw 1` for the version that you changed, and `--approve`.
- **An agent can propose better instructions for itself.** They count only when a person has approved them. In the browser, "Agents" under "Work" shows the approved and the newest version, and the name of the agent under "People" leads to [its page](server.md#the-page-of-an-agent).
- **What it may do** stands in a file `agent.toml` beside it: [The place of an agent](server.md#the-place-of-an-agent).
- **If you refuse every version that you approved,** the agent gets no task until you approve another one.

## Agents without a shell

An agent that has no shell uses the server over MCP. Any program that speaks MCP over HTTP and can send a header works. It cannot log in by a name, so make a key for it:

```sh
WRITER_KEY=$(factkeep server key add --workspace acme --name agents/writer --role work --dir team)
export WRITER_KEY
```

For Claude Code, go to the folder where the agent should work, and type:

```sh
claude mcp add --transport http factkeep http://127.0.0.1:4600/mcp --header 'Authorization: Bearer ${FACTKEEP_KEY}'
```

**Keep the single quotes.** Claude Code keeps this line in your own settings, for this folder only. With single quotes, it holds only the name `FACTKEEP_KEY`, and not the key. Give the key when you start the agent:

```sh
FACTKEEP_KEY=$WRITER_KEY claude -p "Look into your factkeep inbox, claim one task, do it and push the result." --allowedTools "mcp__factkeep"
```

The agent has the [tools for facts](for-agents.md#mcp-server) and seven for the team:

| Tool | What it does |
| --- | --- |
| `inbox` | Shows the tasks that the agent holds and those it can claim |
| `claim` | Takes a task and gives its goal, its inputs with their texts, and what was learned before |
| `read` | Reads a document, or a file in it, and says what a person decided about that version |
| `push` | Gives back documents, facts and what was learned, and ends the task |
| `assign` | Asks for new tasks |
| `hold` | Asks for more time, asks a person, or gives a task up |
| `query` | Asks a tool that the team added, and gives its answer |

Several copies can work with one key at once. Each claim belongs to the copy that made it.

## Your own program

A program that you write can talk to the server over HTTP. It sends JSON, with the key in a header. A second header names the running copy, with a name that each run chooses once. `curl -H @-` reads the key from `echo`, so that other programs on this computer cannot see it:

```sh
echo "Authorization: Bearer $WRITER_KEY" | curl -H @- -H "X-Factkeep-Instance: run-7f3a" \
  http://127.0.0.1:4600/v1/team/claim -d '{}'
```

The answer has the goal, the inputs with their versions, and `held`, which names the claim. Every later request about the task sends `held` back. [Routes](server.md#the-routes) lists them all.

## When it does not go smoothly

| What happens | What to do |
| --- | --- |
| An agent stops in the middle | Nothing. Its claim ends after its time, and another can take the task |
| A task was claimed three times without a result | It waits for a person, so that nobody pays for a loop. Answer it as in [step 6](#6-when-an-agent-has-a-question), or end it for good with "Drop this task" or `--drop` |
| A push is refused with `lost` | The claim ended, and someone else has the task. Nothing of the late push was written |
| A push is refused with `conflict` | Someone changed the same document. Their version is now beside yours: put both together, move theirs away, and push again |
| A push or a new version is refused with `locked` | A task that someone works on holds this key. Wait until it is done |
| An agent is refused with `withdrawn` | You refused every version of it that you had approved. Approve a better one |
| A key is lost | End it at once: [End one, or lose one](server.md#end-one-or-lose-one) |
