# DeepAgent

**It needs Docker or OrbStack today, on a computer that stays on.** So not everybody can start it: see [what you need](#before-you-begin). Without it, all your other agents work as before.

DeepAgent is an agent that works on its own, on a computer that you choose. You write to it, see what it does, and press **Stop**. Your other agents need a window that somebody keeps open. This one starts when there is something to do, and ends after that.

It runs with the DeepSeek Harness, in a container: a closed box on that computer. **It is not there until you turn it on.**

<!-- picture: deepagent.png. The page of the agent stock at work: its steps, and the button Stop -->

## Before you begin

You need three things, and one decision:

- a computer that stays on, with Docker or OrbStack. Both are programs of other companies, and may cost money for yours. Nobody tried it on Linux, and Windows cannot run it
- a key of DeepSeek. Each piece of work costs money there
- somebody who may say yes in the space, and somebody who can type commands on that computer
- **the decision that DeepSeek may read what this agent reads.** Every page that it opens goes to the model of DeepSeek. If a page must not leave your company, do not use DeepAgent in that space.

## Turn it on

1. Follow [the guide of the plugin](../kits/dsh/README.md) on that computer. It has every command, also those of the steps below. The agent gets its own login there, and an entry in the file `runner.toml` with the key of DeepSeek and the limits.
2. Say yes to the plugin in the app. **DeepAgent** then stands in the side list.
3. Give an agent to it: the file `agent.toml` in its folder gets the line `runs = "plugins/dsh"`, and that waits for your yes. Without its login and its entry on that computer, this line starts nothing.
4. Let the computer try its walls with `factkeep runner check`. If one is open, no agent starts.
5. Start `factkeep runner` there, and leave it running.

## Write to it

Open the agent below **DeepAgent**, and write in the field below **Inbox**.

- **Send:** it reads your words when it is done with what it does now. If it does nothing, it starts and answers.
- **Interrupt it:** this button is there only while the agent works. It stops what it does, reads your words now, and keeps its task.

**Inbox** has what people wrote to it, and what became of each message. **Outbox** has its answers.

A message is talk. **For work that should have a result, press "Give work":** that makes a [task](tasks.md). What comes out of it waits for your yes like the work of any agent. Whether it takes tasks is set on its computer.

## Stop it

**Our tests used a stand-in for the container.** Nobody has tried the newest walls and Stop with a real one yet.

**Stop** ends its work with all that it started, and gives back every task that it holds.

- **"Has not stopped yet"** stands there until its computer says that it is done. Below it stands why:
  - **"It is ending all that it started".** Wait a moment.
  - **"Its computer does not answer, so it may still work".** Nobody can stop it from here. Go to that computer. Without the network it ends by itself after an hour at the most.
- **"Stopped by you"** means that its computer confirmed it. It starts again when you press **Let it go on**, or when somebody writes to it.
- **Turn off,** in the menu with three dots, also keeps messages from starting it. Only who [may say yes](people.md#what-each-may-do) sees it. To turn it on again, somebody types `factkeep runner on agents/NAME` at its computer.

It stops by itself after five sessions in a row without a result. [Today](today.md) then says why.

## What it can reach

| | |
| --- | --- |
| Files | Its own folder in the container, and nothing else of that computer |
| Pages | All pages of its space, as [everybody there](people.md#what-each-may-do). It can only propose |
| Network | Factkeep and its model. Others only if somebody names them on its computer |
| Keys | None. The key of the model and its login to Factkeep stay outside of its container |

Its page shows these limits below **Rights**. They can only be read there, and are changed on its computer.

## What it costs

DeepSeek takes money for tokens, which are pieces of the words that the model reads and writes. The page of the agent shows how many it used today, and its limit for the day. A call that no longer fits into the limit is refused before it goes to the model. We tried that with a stand-in for the model. Factkeep counts tokens and knows no prices: look at your account at DeepSeek for those.

## What was not tried

- **Tasks, messages and Stop with the real model.** In our tests a small program played the model.
- **The newest walls and Stop with a real container.** So run `factkeep runner check` yourself before the first start.
- **Work that takes hours** with the real model.
- **Linux.** The runner refuses a container program there that has the rights of root. Nobody has tried one without them.

A container is no safe for work that you do not trust: it shares the core of the system with its computer. Use a computer of its own then. [Limits](limits.md) has more.

## What can go wrong

- **"No computer runs it yet"** or **"Its computer is off".** Start `factkeep runner` there. Messages wait until then.
- **"Nobody said yes to this folder yet, so the agent does not start."** Its handbook waits for a yes in [Today](today.md).
- **"Stopped by itself".** The reason stands below it:
  - **"It used its tokens of today, and goes on tomorrow."** There is no button for this, and messages wait until the next day. Somebody can change the limit at its computer.
  - **It had no result five times in a row.** Read what it wrote, then press **Let it go on**.
- **"It is not known whether the agent read this, because its runner ended in the middle of it."** Press **Send again** if you want to.
- **"Tokens of today are not known yet".** Its computer has told nothing yet. This is no sign that it used none.
- **It does the same wrong thing again.** The folder of its work stays from one session to the next, and what it wrote there too. To begin anew, delete the folder `work` of that agent on its computer, in `boxes` beside the settings of Factkeep. What is only there and not in Factkeep is then gone.
- **Do not write a password to it.** Everybody in the space can read the messages.
