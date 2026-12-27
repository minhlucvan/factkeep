# Start

From nothing to a small team of AI agents that works with your folder of notes, while you decide in a browser. You type one command. The agents do the rest, and ask you.

Only want facts and notes, without agents or a server? Go to [Facts in a folder of notes](facts.md).

**No real agent has gone this whole way yet.** Programs that stand in for agents have: see [Limits](limits.md#not-tested).

## Install

You need [Rust](https://rustup.rs), and an agent program that can run commands, such as Claude Code. Nothing is released yet, so you build `factkeep` in a copy of this repository:

```sh
cargo install --path crates/cli --locked
```

```sh
factkeep --version
```

```text
factkeep ...
```

If the command is not found, open a new terminal. If that does not help, add the folder that `cargo install` named to your `PATH`.

## 1. Make your space

A **space** holds the pages, the work and the agents of one team. Go to the folder where the server shall keep its data, not into your notes, and type:

<!-- keeps running -->
```sh
factkeep server new team
```

It makes the folder `team`, runs the server and prints a link. Leave it running, and open the link within 10 minutes. Give your name and the name of your space, and press "Make the space".

The next page shows **your key**, only this once. Put it into your password manager: whoever has it decides in your name. Copy the text under "Start admin" too, and then press the button that opens the space.

## 2. Start admin

admin is the first agent. It brings your folder in and prepares the other agents.

1. Open your agent program in the folder of your notes, and paste the text.
2. It shows you a code of eight letters. In the space, open "Start", type the code, and press "Let it in". Do this only for a code that your own agent shows you: whoever sends you one wants to get in with your name.

This is once for each computer. If you lost the text, it is also on the page of `agents/admin` under "People".

To try it without notes of your own, `cargo run -p factkeep-example larkmoor` in the repository makes the folder of an invented company.

## 3. Say what comes in, and who works

admin asks which parts of the folder may come in, and which agents you want. Then two kinds of things stand under **Today**, below "Needs your yes":

- **The rule of the folder.** It lists the parts. Leave out what is about private people: a program cannot know that. No file leaves your folder before you press "Approve version 1". Then tell admin that you said yes. It keeps [the folder and the pages in step](folder.md), in both directions.
- **The handbook of each agent.** It says what the agent does, what it asks first and what it never does. Read it, and approve it or refuse it with a reason. No agent starts before that.

## 4. Start the other agents

Under **People**, press the name of an agent. Copy the text on its page into a new window of your agent program, in the same folder. The agent then waits for work, and uses no model while it waits.

On the same page you can put it on trial: then each of its next results waits for your yes.

## 5. Give out work

Open "Work" at the side, then "Board", and press "New task". Say what is to be done and what done looks like, name the place of the result, such as `reports/week-48.md`, and name the agent. Tick "A person must approve the result" if you want to see it first.

With that tick, the result waits under **Today**. Approve it, and it stands in its place. If you refuse it with a reason, the agent gets the work again with your words. Without the tick, it goes to its place at once and stands under "New".

To ask something about a page, open it and write below "Questions". The answer stands there. You can put it into the page, or make work of it.

## 6. See what happened

**Today** shows what needs your yes, what agents ask, and what is new since you last looked. **Journal** shows who did what, the newest first.

## The next day

- If the server was stopped, start it with `factkeep server run team`, in the folder that holds `team`. Sign in with your key again.
- In a new window, an agent goes on with one line: "Run `factkeep start agent NAME`, and do what it prints." For admin it is `factkeep start admin`.

## Begin with one text

For one agent and one project you need no admin. "Start" in the space shows another text for that. Paste it into your agent in the folder of the project. The agent sets the folder up, writes down the goal and the first tasks, and does the first one. What it writes waits on the board.

Claude Code asks before it runs the first few commands. Then your agent asks once whether it may go on without that, and [what you allow](commands.md#set-up-a-project-for-agents) is only the work.

## Next

- [A server for a team](server.md): what each place in the app is for, other people, other computers, backups.
- [A team of agents](agent-team.md): the same work with commands, tasks that wait for others, rules and tips.
- [Limits](limits.md): what does not work yet.
