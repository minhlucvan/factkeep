# Agent team

A short script that waits for tasks and starts one agent program for each. Run it on as many computers as you like: each task goes to one of them. The shop in the examples is invented.

## Who it is for

A team with work that one agent after another can do, or many at the same time: reports for each month, pages to translate, files to read. Each agent works in a folder of plain files, so any program that reads and writes files will do.

## When not to use it

- **One agent can do it in one go.** Then every task you make costs more than it saves.
- **You sit next to the agent and talk to it.** Let it run `factkeep pull` itself.
- **The work changes something outside the folder,** such as sending letters. A task can run twice if a computer stops in the middle.
- **You do not trust those who write the tasks.** The agent program follows them with all your rights. Give it a computer or a container of its own.

## Start

You need the program `factkeep` and a shell, as on macOS and Linux. Copy this folder to a place of your own and open a terminal in the copy. This try needs no server and no AI: `writer.sh` stands in for the agent program.

Make a store and ask for three tasks. The third waits for the other two:

```sh
export FACTKEEP_AGENT=planner
factkeep init --store sqlite://team.db
factkeep assign tasks.json
```

```text
made .../team.db
made .../.factkeep.toml
sys/tasks/.../may  asked for
sys/tasks/.../june  asked for
sys/tasks/.../compare  asked for
```

Now do them. With `ONCE=1` the loop ends when no task is ready:

```sh
export FACTKEEP_AGENT=writer
ONCE=1 ./loop.sh "$PWD/writer.sh"
```

```text
Report on May
  is in .../work/loop-..., with 1 new file. Read TASK.md there first.
  You hold it until ...
report-on-may  version 1  written
The task is finished.
Report on June
  is in .../work/loop-..., with 1 new file. Read TASK.md there first.
  You hold it until ...
report-on-june  version 1  written
The task is finished.
Compare the months
  is in .../work/loop-..., with 3 new files. Read TASK.md there first.
  You hold it until ...
compare-the-months  version 1  written
The task is finished.
No task is ready. To wait for one: factkeep inbox --wait
```

The third task got the results of the first two as files. The one who asked sees all three in the outbox, and can take a result as a file:

```sh
export FACTKEEP_AGENT=planner
factkeep outbox
factkeep artifact get compare-the-months
```

```text
You asked for 3 tasks:
sys/tasks/.../may  version 3, done
  Report on May
sys/tasks/.../june  version 3, done
  Report on June
sys/tasks/.../compare  version 3, done
  Compare the months
Version 1 of compare-the-months is in compare-the-months.md
```

What an agent makes is a proposal until a person approves it, with `factkeep approve` or in the browser with `factkeep review`. On a server, it waits under **Today** in [the web app](../../docs/server.md#the-web-app).

## Use your own

**Your agent program.** The loop starts what you write after it, in the folder of the task. For Claude Code:

```sh
./loop.sh claude -p "Read TASK.md and do the task." --permission-mode acceptEdits --allowedTools "Bash(factkeep *)"
```

The program must end its task with `factkeep push --done`, as `TASK.md` says. If a person handed over a page, it may ask up to five questions first and end with `factkeep ask`. The task comes back to the loop with the answers. If it ends without any of that, the loop gives the task back with the reason. A task that was claimed three times without a result waits for a person.

**Your server.** For more than one computer you need a [server](../../docs/server.md). On each of them, log in once with the key of an agent and start the loop. Leave `FACTKEEP_AGENT` out: the key says who works.

```sh
factkeep login https://facts.example.com < key.txt
```

If a person is logged in on that computer, the agent needs no key. Run `factkeep login --as agents/writer`, and start the loop with `FACTKEEP_AGENT=writer`. In a space that began in the browser, this is refused until a person approved the handbook of that agent, on the page that the refusal names.

**An agent of your own.** An agent is a folder of files, such as instructions and examples. Store it under the name on its key, and let a person approve it. From then on, each task it claims has that folder as `agent/`:

```sh
unset FACTKEEP_AGENT
mkdir writer
echo '# Writer: short words, one idea in each sentence.' > writer/AGENTS.md
FACTKEEP_PERSON=Ana factkeep artifact put agents/writer writer --approve
FACTKEEP_PERSON=Ana factkeep agent pull writer --into copy-of-writer
```

```text
agents/writer  version 1  written
agents/writer  version 1  approved
Version 1 of agents/writer is in copy-of-writer
```

**Settings.** `MINUTES` is how long one task may take, `WORK` is where the folders are made. Nothing deletes the folders of finished tasks: do it yourself when you no longer need them.
