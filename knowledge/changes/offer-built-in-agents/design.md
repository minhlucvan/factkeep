# Design

## The four templates

| Template | What it does | It may | What it is told never to do |
| --- | --- | --- | --- |
| admin | Suggests what comes in, prepares other agents, sorts what has no owner | write | Approve anything, or answer in the name of another |
| researcher | Finds answers in the space, and names the pages that they rest on | only read and answer | Fill a gap with a guess |
| writer | Writes and corrects pages and reports from facts | write | Write a number without its fact |
| builder | Works on code and files in its own folder, and hands in what it made | write | Say that something works that it did not run |

Four, because each differs in what it may do or where it works. A template that is only another tone is no template.

A template is a folder in the program, `AGENTS.md` and `agent.toml`, as `kits` are. After it was taken it is an ordinary agent, and the person changes its handbook as any page. A new version of the program changes no agent that exists.

## How an agent runs

`agent.toml` gets one line, `runs = "plugins/dsh"`. Without it an agent works in a window, so old agents stay as they are. A template has the line. The computer still decides: the line starts nothing that `runner.toml` does not allow.

Rejected: a setting for the whole space. It would change agents that exist, and a person could not see on the page of an agent how it runs.

## admin has no folder

Today admin runs `factkeep folder look` and `sync` in the folder of the person. In our container it cannot, and it must not: the wall that keeps the home folder out is the reason why an agent may work without asking.

| Way | Why not, or why |
| --- | --- |
| Give the container the folder, read-only | Everything in it goes to the model before a person chose, also keys that lie there |
| admin stays in a window | Then the first agent of a space is not the default agent |
| **The runner looks and keeps in step** | `look` and `sync` are programs without a model. They already hold back keys, and nothing comes in before a yes. Chosen |

So a person names the folder once at the runner. admin gets the names and counts of its parts, suggests the rule as today, and after the yes it reads the pages. What it can no longer do is read a file that no person let in, so it finds roles of agents only in files that came in.

## Before the first one runs

One page asks, in this order: which computer runs it, the key, the limit for a day with what that is in money, and the sentence "The pages that this agent reads are sent to DeepSeek and worked on there". The key is typed at the computer of the runner, never in the app, because the server must not have it.

The limit is filled in with 5 million tokens, about 0.40 USD a day for small work, as measured in the trial of `run-dsh-agents`.

## What is not known

- **The trial had ten small tasks.** It says nothing about the handbooks here. So part 3 tries each template on tasks written before, against the same handbook in Claude Code, and a template that fails is left out.
- **Whether people want this default** once they read where their pages go. The window is one press away.

## What would reverse it

A template does clearly worse with dsh than in a window, or DeepSeek changes what it does with what it is sent. Then the line `runs` leaves the templates, and nothing else changes.
