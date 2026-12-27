# Design

## What a person pastes

The owner said on 26 December 2026: a person does nothing but copy one prompt and paste it, from setting up a project to making tasks. So the page "Start" shows one text, and nothing has to be chosen:

```text
Use Factkeep for this project. Do everything yourself, and ask me only what you cannot find out.
1. Run `factkeep login https://facts.example.com` in the background. If it shows a code, write me the code and the page, and end your turn: I must read them first. Go on by yourself when the command ends.
2. Run `factkeep start`, and do what it prints.
If `factkeep` is not installed, show me https://facts.example.com/llms.txt.
```

The text for one agent of a space, such as admin, is one short paragraph with the same two commands. The owner asked for that on 27 December 2026, as the approved design has it.

`factkeep start` without a name has the agent find out where the project stands. It sets up the folder, writes the goal, makes the first tasks and does the first one. The other ways to begin are folded away under "Something else". One step stays with the person: the code, once for each computer.

**One yes instead of many.** The owner asked for this on 26 December 2026. Claude Code asks before each command that is not allowed. So in Claude Code, and only there, the order has the agent ask its person once. After a yes, `init --skills --allow-commands` adds the commands for the work to `.claude/settings.local.json`, the person's own file, and hides it from Git. It refuses with a store of one's own, because there no server stops an agent from accepting its own facts. An agent could run the command without having asked. Then Claude Code itself still asks in its usual mode, since the command never allows itself.

An agent program may ask before it runs a command or uses the network. That is right, and the page says so. Codex, for example, has [no network in its usual sandbox](https://developers.openai.com/codex/config-advanced).

**A link for Claude Code.** It has [links that open it with a text filled in](https://code.claude.com/docs/en/deep-links), up to 5,000 characters. It sends nothing before the person presses Enter. Such links work only after Claude Code was used once on that computer, so the text to copy is always there too.

## Joining without a key in the text

What is pasted into an agent stays in its history, so a key must not be there. `factkeep login ADDRESS` without a key does this:

1. It asks the server to join, and gets a code of 8 letters for people and a long secret for itself. It prints the address of the page and the code.
2. The person, who is signed in there, sees the name of the computer and **types the code**. Typing it, not only pressing a button, makes it hard to let in the computer of someone else by mistake.
3. The computer gets the login for computers that we have: 90 days, at most `work`, and it decides nothing.

| Rule | Value |
| --- | --- |
| A code lives | 10 minutes, and once |
| Wrong codes | After 5 in a row by one person, none is taken for 10 minutes |
| Codes that wait | 100 for a server. Then the request is refused |
| What the server keeps | Hashes, and nothing after the end |

This is the way of [RFC 8628](https://www.rfc-editor.org/rfc/rfc8628), which televisions use. The request to join comes from someone without a key, so it must cost the server little and tell nothing about its workspaces. After joining, the agent logs in by its own name, as today.

## The orders

`factkeep start NAME` prints Markdown for an agent. The texts are in the program, like the help. A server cannot change them, so nobody who can write in a workspace can put orders there.

| Name | What the agent does | It ends when |
| --- | --- | --- |
| none, or `begin` | Finds out where the project stands, sets it up, writes the goal and first tasks for itself, and does the first | The first result is handed in |
| `new-project` | Asks what the goal is, writes the goal, the page `how-we-work` and up to five first tasks for itself | The person sees them on the board. The documents are proposals |
| `this-project` | Reads the folder and changes nothing in it. Proposes facts with their sources, and the page `how-we-work` from what it found, such as `AGENTS.md` | The person has a list to approve |
| `workflow` | Asks what comes again, and who decides. Makes tasks in a row, and a document that describes them | A try with invented data has run through once |
| `task "…"` | Makes the task from the words, claims it and does it | It is handed in |
| `next` | Takes the task that waits longest, and does it | It is handed in, or nothing waits |

**What is written into a project:** `.factkeep.toml`, and the skill in the folders where Claude Code and Codex look for it. `factkeep init --skills` does it, so that no agent makes up its own way. It shows what it will write, never replaces a file with other content, and does not touch `AGENTS.md` or `CLAUDE.md`. For these it prints two lines that the person can add.

**By a timer:** `factkeep start next` is one line, so whatever starts an agent at a time of day can use it: the timers of the agent programs, `cron`, or the CI. The page shows the line for each.

## The runner for any task

The runner of `run-plugin-bundles` learns one more word in the settings of its computer:

```toml
[agents."agents/writer"]
start = ["claude", "-p", "Read TASK.md and do the task.", "--permission-mode", "acceptEdits"]
takes = "every task for it"
at_once = 2
per_day = 50
folder = "~/work"
```

- **Without `takes`, it starts the agent only for bundles.** So turning on the runner for a bundle does not hand over all tasks.
- **It claims first, and starts then.** Two runners, or a runner and a person, never do the same task.
- **When it stops:** at the limit for a day, after five starts in a row that ended without a result, or when a person presses stop. It gives back what it holds.
- **What it knows of the cost** is the number of starts and minutes. Money only if the agent program says it. The page does not guess.

`factkeep runner install` makes it start with the computer, as a service of that person and not of the system: `launchd` on macOS, `systemd` on Linux, the task scheduler on Windows. `factkeep runner remove` takes it away. On a server it is the same program beside the server, as a user of its own, because an agent can run commands and must not reach the folder of the server.

## The page "Runners"

For each: its computer, whose login it is, when it was last seen, which agents it may start, what runs, how many starts today, and why it stopped. A person can stop one, or one agent on it. **A page can stop and never start or allow:** the settings are only on that computer.

## With a manager

One rule: **the manager decides when an agent wakes, and Knowstrata what is known and what waits.** There are two ways:

| Way | How | When |
| --- | --- | --- |
| Tasks are ours | The manager starts `factkeep start next` for an agent, by its timer | The team uses our board |
| Tasks are theirs | The agent works on a ticket of the manager, and uses us for facts, artifacts and approval. `--event` names the ticket | The team uses the board of the manager |

Not both for the same work. The guide has the example for Paperclip. A test starts our side as a manager would: a clean environment, a login in one variable, and a run that is cut off.

## Looked at instead

- **A code or a key in the pasted text.** One click less. But it stays in a chat, and people share those.
- **An address that the agent reads, with the order there.** Then whoever controls the server gives orders to an agent with the rights of the person. An order in the program can be read before.
- **Installing by the pasted text.** An agent that downloads and runs a program from a page is what people should not get used to. The person installs it once.
- **A desktop app first.** It would need all of this inside, and helps nobody on a server.
- **Being the manager.** Paperclip and others do that, with org charts and budgets. We would build it again, and worse.

## What would reverse it

- Of five people who never saw it, fewer than four reach a first result by pasting in ten minutes, with the program installed. Then the page is wrong, and no service is built on it.
- People who use a manager never turn on the runner for ordinary tasks. Then it goes back to bundles only.
