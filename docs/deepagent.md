# DeepAgent

**It works only on a Mac for now, and its key costs money.** See [what you need](#before-you-begin). Without it, all your other agents work as before.

DeepAgent is an agent that works on its own, on a Mac that you choose. You write to it, see what it does, and press **Stop**. Your other agents need a window that somebody keeps open. This one starts when there is something to do, and ends after that.

It runs with the DeepSeek Harness, a program for agents, behind a wall of macOS that keeps it in one folder. **It is not there until you turn it on.**

**Not all of it is proven yet.** The real harness with the real model has worked behind this wall on one day, in one invented space of 226 pages. Our tests of Stop and of the limits passed, in one run on one computer, with a small program in the place of the harness. Read [what was not tried](#what-was-not-tried) before you begin.

![The page of the agent buyer, with Stop and Give work. A question waits in its inbox, because its computer is off](pictures/deepagent.png)

## Before you begin

- **A Mac that stays on.** On Linux and Windows no such agent starts, and the runner says so.
- **Three programs on it:** Factkeep, Node, and the DeepSeek Harness. The harness comes from npm into a folder of its own, in exactly the versions that a person approved.
- **A key of the model provider.** Each piece of work costs money there. It is a key of DeepSeek, unless admin's model is another route.
- **Two people, or one who is both:** one who may say yes in the space, and one who can type commands on that Mac.
- **A decision: DeepSeek may read what this agent reads.** Every page that it opens goes to the model of DeepSeek. If a page must not leave your company, do not use DeepAgent in that space.

## Turn it on

### admin, in one click

1. Open admin's page — a new space's first step on **All pages** points there — read its handbook and press **Start admin**. This one click is your yes to its handbook, its round each morning and the program that runs it.
2. If no DeepSeek key is saved yet, one small dialog asks for it once, with a link to where to get it. It is kept in Vault and never shown again; something else may read it. In the desktop app, Factkeep prepares the runner and starts it with a daily limit of 5 million tokens; nothing else is asked — no Mac chooser, no command, no code, no download or limit question. On a browser away from the desktop app it says plainly that a built-in agent works by itself in the Factkeep app on a Mac, and offers Claude. What admin reads goes to DeepSeek, unless its model is another route.
3. **The advanced way in a terminal:** run `factkeep runner setup admin` on the Mac that stays on. It asks for privacy, the download, a key only when the model is not a route with a saved key, and the daily limit; then go back to admin's page and press **Start admin**. The command stays for a computer that a person sets up by hand.
admin then looks through the space at once, and after that each morning at 06:00 UTC. A no to one of the first two questions ends the setup. Without a key, nothing goes to the model either, and the same command goes on from there later.

**It starts by itself when you log in on that Mac.** Terminal says how to end that.

### Another agent

A researcher, a writer and a builder come with the program too. Press **New agent** on Members: one small form asks a name, what it should take care of and **With** (Built-in, Claude Code, Claude Cowork, Codex, Another); the presets researcher, writer and builder are one-click adds. Its page shows its handbook and one main button — **Start <name>** is the yes. Its page says what it reads, whether it may write, where it works and what it costs. goes on with the same steps as for admin. In Terminal, `factkeep agent take researcher` does the same as **Add**.

### An agent or a plugin of your own

The marketplace also takes a folder from your computer. Press **Choose a folder**. A folder with `AGENTS.md` at its top is an agent, and one with `plugin.toml` is a plugin. It comes in under the name of the folder and waits for your yes, so read it first. Hidden files and `node_modules` stay on your computer, and at most 200 files come in.

**Nobody checked such a folder for you.** Factkeep looks only for what looks like a key or a password in it.

### By hand

[The guide of the plugin](../kits/dsh/README.md) has every command, for other settings. What the setup writes stands in the file `runner.toml` of that Mac.

## Write to it

Open the agent under **Members**, and write in the field at the end of its **Overview**, or below **Inbox**.

- **Send:** it reads your words when it is done with what it does now. If it does nothing, it starts and answers.
- **Interrupt it:** this button is there only while the agent works. It stops what it does, reads your words now, and keeps its task.

**Overview** shows what admin found in its last round. **Look again now** asks for another one, which costs tokens like each round. **Settings** says at what time it looks by itself.

**Inbox** has what people wrote to it, and what became of each message. **Outbox** has its answers.

A message is talk. **For work that should have a result, press "Give work":** that makes a [task](tasks.md). What comes out of it waits for your yes like the work of any agent. Whether it takes tasks is set on its computer.

## Stop it

**Read the page of the agent after a Stop, and do not only trust the button.** With the real harness we tried Stop once: no program of it was left after 2.2 seconds, and the page said so after 2.3. Our own test of the whole Stop [ran once](#what-was-not-tried), and passed.

**Stop** ends its work with all that it started, and gives back every task that it holds.

- **"Has not stopped yet"** stands there until its computer says that it is done. Below it stands why:
  - **"It is ending all that it started".** Wait a moment.
  - **"Its computer does not answer, so it may still work".** Nobody can stop it from here. Go to that Mac. If the runner still runs there and cannot reach Factkeep for an hour, it ends the work by itself.
- **"Stopped by you"** means that its computer confirmed it. It starts again when you press **Let it go on**, or when somebody writes to it.
- **Turn off,** in the menu with three dots, also keeps messages from starting it. Only who [may say yes](people.md#what-each-may-do) sees it. To turn it on again, somebody types `factkeep runner on agents/NAME` at its computer.

It stops by itself after five sessions in a row without a result. [Today](today.md) then says why.

## What it can reach

| | |
| --- | --- |
| Files | Its own folder. It can also run and read the programs of macOS, of Homebrew, and those that you named. Your own files are closed to it |
| Pages | All pages of its space, as [everybody there](people.md#what-each-may-do). It can only propose |
| Network | Factkeep and its model, through a small program that stands between: its proxy. Others only if somebody names them on its Mac |
| Keys | None. With an agent's access, the key of the model is added by Factkeep's router; otherwise the proxy adds it. Its login to Factkeep stays with the proxy and the runner. It cannot read the settings of your other programs, the keychain or the clipboard |

Its page shows these limits below **Rights**. They can only be read there, and are changed on its Mac.

### What the wall does not hold

- **What it reads can leave.** It goes to its model, and it can go to every host that somebody named.
- **It runs as you do.** One hole in macOS is enough to get out. For work that you do not trust, use a Mac of its own.
- **It learns a little about the Mac,** such as its name and model.
- **Memory is looked at once a second.** A fast program can go far over its limit before it is ended.
- **Apple calls this kind of wall deprecated.** A new macOS can end it. Then no such agent starts, or a Stop says that it is not proven.

[The limits](limits.md#scripts-of-a-team) have the whole list.

## What it costs

The provider of its model takes money for tokens, which are pieces of the words that the model reads and writes: DeepSeek, unless the agent's model is another route. The page of the agent shows how many it used today, and its limit for the day. A call that no longer fits into the limit is refused before it goes to the model. A call that fails at the provider before its answer begins uses no tokens of the day. After 100 of them on one day the agent stops until tomorrow. We do not know whether the provider takes money for such calls, so your bill can be higher than the count. If the provider refuses the key, or says that the account has no money left, the agent stops at once, and its page says which of both it was. Put it right, then let the agent go on. In our trial with the real model, one agent reached a limit of 5 million tokens in a little over 5 minutes. It had read about 60 pages one by one and really used about 2.15 million. The rest had been set aside for calls that failed, which counted at that time. Factkeep counts tokens and knows no prices: look at your account at the provider for those. Settings → **Access** → **Models** counts today's tokens and calls per route and agent.

## What was not tried

- **More than one space, one model and one day** with the real DeepSeek Harness. In our tests that run by themselves, a small program of ours plays the harness and the model.
- **Work that takes hours.**

All of this was on one version of macOS, 27.0.1.

What did run, with the real wall:

- The agent sees its own folder and finds no way out, and `factkeep runner check` notices an open wall.
- Stop ends the work and all that a command left behind, and gives the task back.
- When the runner is killed, nothing goes on, and no message is given twice.
- An agent with too much memory or too many programs is stopped. One that grows fast can go over the limit before it is seen.

The last three ran once, on one computer.

## What can go wrong

- **"No computer runs it yet"** or **"Its computer is off".** Start `factkeep runner` there. Messages wait until then.
- **"Ready", and nothing happens.** The page says "Its computer is off" only after three minutes without a sign from its runner. So look whether `factkeep runner` is on. `factkeep runner check` is no such sign, because it starts nothing. When the server has just started, the page can say "Its computer is off" for up to two minutes, although the runner is on.
- **"Nobody said yes to this folder yet, so the agent does not start."** Its handbook waits for a yes in [Today](today.md).
- **"Stopped by itself".** The reason stands below it:
  - **"It used its tokens of today, and goes on tomorrow."** There is no button for this, and messages wait until the next day. Somebody can change the limit at its computer.
  - **"Its model failed too often today, so it goes on tomorrow."** 100 calls to DeepSeek failed. Look whether DeepSeek has a fault.
  - **Its model does not take the key any more, or the account has no money left.** Put that right first, then press **Let it go on**.
  - **It had no result five times in a row.** Read what it wrote, then press **Let it go on**.
- **"It is not known whether the agent read this, because its runner ended in the middle of it."** Press **Send again** if you want to.
- **"Tokens of today are not known yet".** Its computer has told nothing yet. This is no sign that it used none.
- **It does the same wrong thing again.** The folder of its work stays from one session to the next, and what it wrote there too. To begin anew, delete the folder `work` of that agent on its computer, in `boxes` beside the file `runner.toml`. What is only there and not in Factkeep is then gone.
- **Do not write a password to it.** Everybody in the space can read the messages.
