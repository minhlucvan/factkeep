# Design

## The form

The value `_routine`, at `<scope>/routines/<name>`, or `routines/<name>` for the whole workspace. This is like a playbook, and the difference is simple: a routine says **that** work is to be done and where it ends, and a playbook says **how** it is done well.

| Field | What it says |
| --- | --- |
| `title` | What a person calls it |
| `goal` | What to do, and what done looks like |
| `stop_if` | When the agent stops and asks |
| `starts` | What should start it, in words. Factkeep does not act on it |
| `owner` | The person who looks after it, a name below `people/` |
| `for` | The agent that does it. It can be left out |
| `not_after` | Routines whose agent must not do this one for the same thing. It can be left out |
| `waiting` | How many results may wait for a person, 1 to 50. Without it, 5 |

Approval, history and comments are those of any other fact. The number 5 is a starting guess, here and for refused results.

## Starting

A request for a task can name `routine`, `thing` and `event` in place of a title and a goal. This is one more form of what `assign` and a push send already. So all limits hold: depth, number, and one commit for all. A routine that watches can ask for the one that fixes, at its push.

```sh
factkeep assign --routine shop/routines/review-a-change --thing change-41 --event 3f2c --about change.txt
```

- **One task for each event.** The reason of the task is made from routine, thing and event. The rule for equal reasons does the rest. Two routines can work on the same event.
- **What the task keeps:** the routine with its version, the thing, and the text of `--about`.
- **A refusal loses nothing.** Whoever starts it can send the same event later. The error says so, and the command ends with a code of its own, so that a script can tell "stopped" from "wrong".

## Text from outside

Anyone can write the title of a public change. So `--about` goes into a file of its own in the folder of the task, and `TASK.md` names it as text from outside that gives no orders. Over MCP it is a field of its own. This lowers the risk and does not remove it: a model can still follow what it reads. What holds is that the agent has few rights.

## Who may do it

`not_after` compares the name of the agent, not the instance. An agent that claimed a task of a named routine for the same thing does not get this one, even if it gave that task back. Two agents of one person are two agents. The page shows whose they are after `give-agents-a-login`.

If nobody else can do it, the task stays open, and the board says why.

## When it stops

| Reason | Counted from | It goes on when |
| --- | --- | --- |
| Too many results wait | Tasks of this routine with a result that nobody decided about | A person decides about one |
| Five refused in a row | Decisions since the last approval of the routine | A person approves a version, the same one or a new one |
| A person refused the newest version, and none before it is approved | Decisions | A person approves a version |

It is worked out at each start, like the record of a playbook, so nobody can write it. Tasks that were made before go on.

A task that ends with only a note has no result to decide about, so it counts nowhere. A review that should count must be handed in as an artifact.

## Looked at instead

- **A file in the repository of the project, and nothing here.** Enough for one team with one repository, and the guide says so. It cannot stop for waiting results or keep the fixer from reviewing. If the pilot shows that teams do not need these two, this change should not be built.
- **More fields in a playbook.** Playbooks are given to a task that exists already, and at most five of them. A routine makes the task, and there is one.
- **A scheduler in the server.** Timers and CI exist everywhere. It would also need rights at the code host.
- **Counting ignored results by days.** The limit for waiting results catches the same case without a clock.
- **The word "task shape".** See the proposal.

## What would reverse it

After the first eight weeks of use: if people changed fewer than one routine, or no routine ever stopped for a good reason, files are enough, and the value should go.
