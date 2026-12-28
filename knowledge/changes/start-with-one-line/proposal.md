# Start by pasting one line, and add a manager only if you want one

## Why

Today a person starts a server, makes a key, logs in, installs a skill, writes a task and starts an agent. The guide for that has many steps. The owner said on 26 December 2026 how it should be: the simplest way is to open Claude Code or Codex and paste a command from our setup page. It begins a new project, sets up an existing one, sets up a workflow, or does a task. Whoever wants it handier installs something that looks after local agents, runs the same on a server, or uses an agent manager.

People also have such managers already. [Paperclip](https://github.com/paperclipai/paperclip) wakes agents for assigned work and by timer, and keeps budgets. We should work with it, and not be needed instead of it.

## What Changes

**The same work, started in four ways.** Tasks, claims, history and approval stay the same, so a team can change the way at any time, or mix them.

| Way | Who starts the agents | What you install |
| --- | --- | --- |
| **Paste** | You, in Claude Code, Codex or another agent program | `factkeep` |
| **Service** | A runner on your computer | The same program. One command turns it on |
| **Server** | The same runner on a server or in a container | The same program |
| **Manager** | Paperclip, a timer, the CI or anything else | What the manager needs |

- **A page "Start"** in the web app. You copy one short text for your agent, and need not choose anything. For Claude Code there is also a link that opens it with the text filled in.
- **The text has no key in it.** The computer asks to join, and you allow it on that page with one click.
- **Five things to begin with:** a new project, a project that exists, a workflow, one task that you describe, and the next task that waits. Each is an order that our program holds, so the text to paste stays short.
- **The runner starts agents for any waiting task,** not only for tools of a bundle, if you turned that on. It can start with the computer, and a page shows what runs, with a button to stop it.
- **A guide and a test for managers:** what they start, which login they use, and what to do so that two boards do not say different things.

## Capabilities

### New Capabilities

- `first-steps`: from an empty computer to the first result, with one pasted text
- `agent-runner`: agents that are started for waiting tasks on a computer that someone chose

### Modified Capabilities

None. Each way that works today goes on as it is.

## Impact

- **Owner of the change:** `crates/server` and `crates/review` for the page and for joining, `crates/cli` for `login`, `start` and `runner`. No new import rule
- **Needs first:** the runner of `run-plugin-bundles`, parts 1 and 2. Pasting does not need it
- **The [Vision](../../Vision.md) changed once more, and the owner accepted that with this plan** on 26 December 2026: [[D-paste-first-manager-if-wanted]]. It said that a runner starts the tools of an approved bundle. After this it can also start the agents that its own settings name, for ordinary tasks. It stays something one turns on, and it is no manager of a company of agents
- **Pasting is easy only after a release.** Until then someone must build the program from source

## Not in this change

- **A desktop app.** The service and its page do the same work in a browser. An app would add a window, an icon and one click to install, and also signed builds for each system. I propose it as the next change, if people who tried the service still miss it
- **An adapter inside Paperclip.** Its process adapter can start our command. A package of our own waits for a user who needs it
- **Moving tickets between boards**
- **Starting an agent on someone else's computer from the web app.** A task waits, and the runner there decides by its own settings
