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

**Two harnesses for admin in 0.3.** On 29 December 2026 the owner wrote: "yes, 0.3 I want to have 2 agent runtme for admin and compare", and "dsh is use for real agent work like cowork or coding etc", and then: "basicaly they are 2 agent and 2 agent runtime". So there are two agent programs, each with a harness of its own, and neither is a part of the other:

- **admin can run with the own agent of the owner or with `dsh`.** The own one comes on `claude/our-admin`, after this change. Until then the list `HARNESSES` has `dsh` alone.
- **researcher, writer and builder run with `dsh`.**
- **One value says it:** `runs` in `agent.toml`. The yes can name another one with `with`, and so can the command with `--with`. No code says that admin runs with a certain one.
- **The page gets the choice when there are two.** That needs a drawing and the owner's yes to it, because the download, the size and the price differ.
- **They can work together, too.** The owner added: "I can test them and even let they collabration". Both stand in one space, each below its own name. admin gives a [task](../../../docs/tasks.md) to an agent on `dsh`, such as `agents/builder`, and that one hands its result in. No agent writes a message to another one. One runner on one Mac serves both, with the login of admin. By default it runs one of them at a time: `at_once` in `runner.toml` changes that.
- **The comparison** is part 3: the same tasks, the same model and an invented space in two copies, with the marks written before any run. It costs money, so the owner names the limit first.

## admin has no folder

Today admin runs `factkeep folder look` and `sync` in the folder of the person. Behind our wall it cannot, and it must not: the wall that keeps the home folder out is the reason why an agent may work without asking.

| Way | Why not, or why |
| --- | --- |
| Open the wall for the folder, read-only | Everything in it goes to the model before a person chose, also keys that lie there |
| admin stays in a window | Then the first agent of a space is not the default agent |
| **The runner looks and keeps in step** | `look` and `sync` are programs without a model. They already hold back keys, and nothing comes in before a yes. Chosen |

So a person names the folder once at the runner. admin gets the names and counts of its parts, suggests the rule as today, and after the yes it reads the pages. What it can no longer do is read a file that no person let in, so it finds roles of agents only in files that came in.

## Before the first one runs

One page asks, in this order: which computer runs it, the key, the limit for a day with what that is in money, and the sentence "The pages that this agent reads are sent to DeepSeek and worked on there". The key is typed at the computer of the runner, never in the app, because the server must not have it.

The limit is filled in with 5 million tokens, about 0.40 USD a day for small work, as measured in the trial of `run-dsh-agents`.

## What the owner said to the drawing

The [drawing](https://claude.ai/artifact/BWc9kJkJnFMMRMau8mbkUM) is private. On 29 December 2026 the owner wrote: "Build it as drawn". That includes one yes for three things: the handbook of admin, its round each morning, and the program that runs it.

- **One press, three versions.** Each is written and approved by itself, in the name of the person, so each can be taken back alone.
- **It takes a yes that a decision takes:** a person who is signed in with their own key. No agent and no login of a computer can send it.
- **The computer allows by itself.** The command in the terminal writes the exact files of the program that it came with into `runner.toml`. If the space approves other files, nothing starts there. So the two yes are still two, and neither replaces the other.

Two things are more than the drawing shows:

- **The command has the address of the server at its end.** A Mac that was never there does not know it.
- **The runner starts when the person logs in.** The drawing says that admin works as long as the Mac is on. So the command writes a file for `launchd`, says where it is, and how to end it.

The highest cost for a day is worked out as if each token were the dearest one: 1.20 USD for a million, the [price](https://api-docs.deepseek.com/quick_start/pricing.md) for words that the model writes in the busy hours, as read on 29 December 2026. So 5 million cost at most 6 USD. In the trial, 8.7 million tokens cost 0.13 USD, and a round of 1 million about 2 cents.

**The published crate needs files from outside its folder.** `crates/server/src/offered.rs` takes them from `kits/dsh/dsh` and `kits/space-admin`. Whoever publishes the crates has to bring both folders into the copy, or the server does not build there.

## What is not known

- **The trial had ten small tasks.** It says nothing about the handbooks here. So part 3 tries each template on tasks written before, against the same handbook in Claude Code, and a template that fails is left out.
- **Whether people want this default** once they read where their pages go. The window is one press away.

## What would reverse it

A template does clearly worse with dsh than in a window, or DeepSeek changes what it does with what it is sent. Then the line `runs` leaves the templates, and nothing else changes.
