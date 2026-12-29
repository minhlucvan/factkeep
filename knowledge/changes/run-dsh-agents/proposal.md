# Agents that run by themselves with the DeepSeek Harness

## Why

A team can give work to an agent today, but a person must start most agents by hand, and nobody can talk to one while it works. The owner asked on 28 December 2026 for a plugin that runs agents with the DeepSeek Harness (`dsh`): pages to manage them, a runner on the same server or far away, messages, and all that Claude Code can do. The agents work by themselves, with care for safety and for what they use up.

`dsh` cannot be the wall around itself. It is a [preview that its makers do not call safe](https://github.com/deepseek-ai/deepseek-harness/blob/master/SAFETY.md). Its sandbox limits which files are written, and leaves reading and the network open. In [CVE-2026-82533](https://www.ox.security/blog/cve-2026-82533-deepseek-harness-ai-agent-sandbox-escape/) an agent used that open network to switch the sandbox off. So the walls and the limits must be ours, and stand outside of it.

## What Changes

- **A bundle can bring a harness.** That is a program that runs agents and speaks the [Agent Client Protocol](https://agentclientprotocol.com). The first one is `dsh`, in `kits/dsh`. A person approves the version, and each computer allows it, as with every bundle.
- **A bundle can bring pages.** Once it is approved, its pages stand in the app: a list of its agents, and on the page of each agent what it does, what it used, and its limits. A bundle says which parts it shows, and brings no code for the browser.
- **The agent works behind a wall.** On a Mac that is the one of macOS. It has its own folder and nothing else of the computer. All its traffic goes through a proxy of ours, only to hosts that the computer allows. Inside, it uses its shell and its files without asking.
- **It never holds a key.** The proxy adds the key for the model and the login for Factkeep.
- **Limits that it cannot change:** tokens for each day, memory, processes, disk, hours for each task, and agents at one time.
- **It stays.** A session lives on between tasks and messages, and after a new start of the runner. The agent keeps its folder.
- **A person writes to it on its page,** and it answers there. "Stop" ends what it does.
- **The runner can be anywhere.** It calls the server, and the server never calls it. So a computer far away needs no open port, and one runner on the server's computer is the same program.
- **What it makes is a proposal,** as today. Approvals and mandates decide what counts.

## Two rules that changed

The plan went against words that the owner had accepted. The owner accepted the plan and these two changes on 28 December 2026, and both notes have the new words.

1. **[Vision](../../Vision.md), "What it is not".** It said only "an agent manager" and "a chat app". New words after the sentence about ordinary tasks: "It may keep such an agent running between tasks, behind a wall and with limits, and people may write to an agent on its own page. There are no channels, no talks between people, and no chat in front."
2. **[D-paste-first-manager-if-wanted](../../decisions/D-paste-first-manager-if-wanted.md).** It said that a page can stop a runner and never start it. New: the computer still decides which agents may run and within which limits, and no page can widen that. Within it, a message from a person may wake an agent.

The reasons are in [D-the-wall-is-ours](../../decisions/D-the-wall-is-ours.md).

## Capabilities

### New Capabilities

- `agent-wall`: what an agent that runs by itself can reach and use up, and who holds it to that
- `agent-sessions`: how an agent stays, takes work, stops, and comes back after a failure
- `agent-messages`: how a person and an agent write to each other, and what people see of its work
- `bundle-pages`: how an approved bundle brings pages into the app

### Modified Capabilities

None. A bundle without a harness and without pages works as before.

## Impact

- **Owner of the change:** `crates/cli`, which has the runner, for the wall, the proxy and the session. The shapes go to `crates/contract`, the pure rules to `crates/core`, the messages to `crates/team`, the live work to `crates/server`, and the pages to `crates/review`.
- **No new crate, no new import rule and no new library.** The protocol is JSON in lines, and the parts for HTTP are in the workspace.
- **The computer of the runner must be a Mac** for now. It needs no other program for the wall.
- **It needs first:** `run-plugin-bundles`, part 3 of `start-with-one-line` (the runner for any task), and `give-an-agent-its-page`. It is better with `keep-secrets`, and does not wait for it.
- **It comes after 0.1.** The design of 0.1 is final and does not have these pages.

## What the trial showed

On 28 December 2026 `dsh` did ten of ten small tasks in our containers for 0.03 USD, and so did Claude Code. All 22 walls held. The bar is met, so the plan stands, with four changes in how the runner works. The containers were replaced by the wall of macOS on 29 December 2026, and `dsh` itself was not tried behind that one yet. Long work and a limit for the disk were not tried. They have places in [tasks](tasks.md), and the numbers stand in [verification](verification.md).

## Not in this change

- **Linux and Windows** as the computer of a runner. For Linux, look at `bubblewrap` first.
- **Virtual machines** for work that nobody trusts. The wall shares the core of the system. `design.md` says for what that is not enough.
- **Agents that write messages to each other.** They hand over tasks, as today, where depth and limits hold.
- **Other harnesses.** Others speak the same protocol, but only `dsh` is tried and promised here.
- **The web app of `dsh`, its desktop app and its own accounts.**
- **A plugin inside `dsh`.** `design.md` says when it would be worth it.
- **Publishing an image.** A person builds it from the file in the kit.
