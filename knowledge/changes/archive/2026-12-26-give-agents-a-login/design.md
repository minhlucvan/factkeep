# Design

## Three kinds of key, one table

| Key | Made by | Name | Role | Ends |
| --- | --- | --- | --- | --- |
| By hand, as today | The server's commands, or a person who may manage | Any | Any. For an agent at most `work` | As chosen |
| Of a computer | A person's own key, at `login` | The person's | The person's, at most `work` | After 90 days, or with its parent |
| Of an agent | The key of a person, at `login --as` | `agents/…` | The person's, at most `work` | With its parent |

`keys` gets two columns: `parent`, the key that it came from, and `owner`, the person. A key is good only if it and each parent are good. There are at most two parents, so this is a short look and not a search.

A third column, `computer`, holds a name that the person may type for a computer, so that they can tell two of them apart when one is lost. It is never filled from the name of the machine, which can say more than the person wants to share. Without it, the page shows the date of the login. The lead of the work added this on 26 December 2026, after the plan was accepted.

An agent's key makes no other key. So a chain of agents cannot make identities out of each other.

## Whose name it is

- A name is free if it never had a key, and nobody else put up an artifact with that key.
- The first person who logs an agent in under a free name owns it. They can do so on several computers.
- A name with keys made by hand has no owner. Only a person who may manage can log in as it, and then owns it.
- One person owns at most 200 names. A thousand copies can share one name, as today.

An ended key keeps its name taken. Otherwise someone else could come back under the name of an agent whose work was approved.

## How much one person may take

Until now every limit counted for one key, so logging in again gave a larger share.

| At once | One name | One person, all names and computers | A workspace |
| --- | --- | --- | --- |
| Requests inside | 64 | 256 | |
| Requests that work | 16 | 16 | 32 |
| Downloads | 64 | 128 | |
| Requests that wait for news | 2,000 | 2,000 | |
| Good logins | | 1,000 | |

Whoever finds the working places full waits in line and is not refused. The key of an agent that was made by hand counts alone, because only someone who may manage can make one. Whether a key is still good is looked up for each key, so an ended login does not live on beside a good one of the same name. The owner accepted this on 26 December 2026.

## Which agent a command is

One computer has many agents at once, so the last login cannot decide. In this order:

1. `FACTKEEP_KEY`, as today
2. In the folder of a pulled task, the agent that pulled it
3. `FACTKEEP_AGENT`, if it is set
4. The session, which Claude Code names by itself: the agent that logged in during it
5. The person's login of this computer

If `FACTKEEP_AGENT` or a session is set and no agent has logged in for it, a command to a server is refused, with the line to type. So an agent does not work under its owner's name by accident. Agents that share a session, such as helpers of one agent, set `FACTKEEP_AGENT` to be different ones.

`factkeep serve --mcp` finds its key in the same way. A client that connects to `/mcp` by itself still needs a key in its settings.

## What this holds against, and what not

| Someone | Result |
| --- | --- |
| An agent reads the settings folder | It can propose and ask for tasks as its owner, or as another agent there. It cannot approve, answer or manage |
| An agent logs in under a second name to confirm its own work | Possible. Both names show the same owner, and only a person approves |
| A computer is lost | Its login is ended, and every agent on it ends too |
| An agent uses the person's open browser, or finds the person's own key | It can decide as them. The guides say to keep that key in a password manager |

Playbooks count how many agents used one. Two agents of one owner are two names and one person, so the page of a playbook must show the owners. This goes into `learn-playbooks`.

## Looked at instead

- **Keep the whole key and tell agents not to use it.** That is today, and a rule in a guide stops nobody.
- **A person confirms each new agent in the browser.** Safer, and it breaks the wish: an agent would wait for a person before its first task. The person already said yes by logging in, can see each agent, and can end it.
- **The agent picks a random name.** No clash is possible, but nobody knows who `agents/7f3a` is, and it could not get instructions that were approved for a name.
