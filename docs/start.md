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

The next page has two things, each with a button that copies it:

1. **The text for admin.** You need it now, in the next step. There is no key in it.
2. **Your key,** for later. With it you sign in again. It is shown only this once, so put it into your password manager: whoever has it decides in your name.

Then press the button that opens the space. It leads to "Start", where you type a code in the next step.

## 2. Start admin

admin is the first agent. It brings your folder in and prepares the other agents.

1. Open your agent program in the folder of your notes, and paste the text.
2. It shows you a code of eight letters. In the space, open "Start", type the code, press "Go on" and then "Let it in". Do this only for a code that your own agent shows you: whoever sends you one wants to get in with your name.

This is once for each computer. If you lost the text, it is also on "Start".

From here on, **Pages** shows the five steps of a new space at its top, with a tick at what is done and a button for what comes next. They go away when all is done, or after 14 days.

To try it without notes of your own, `cargo run -p factkeep-example larkmoor` in the repository makes the folder of an invented company.

## 3. Say what comes in, and who works

admin asks which parts of the folder may come in, and which agents you want. Then two kinds of things stand under **Today**, below "Needs your yes". Each line is a sentence, and leads to what it is about:

- **"admin suggested what comes in from the folder".** Read which parts these are, how many files each has, and what the program holds back. Leave out what is about private people: a program cannot know that. No file leaves your folder before you press the button below, such as "Yes, bring these 174 in". Then tell admin that you said yes. It keeps [the folder and the pages in step](folder.md), in both directions.
- **"admin wrote a handbook for reporter",** one for each agent. It says what the agent does, what it asks first and what it never does. Read it, and press "Yes, this is right", or "No" with a reason. No agent starts before your yes.

## 4. Start the other agents

**People** shows each agent with its job, what it may do, and whether it is at work. Press the name of one. Copy the text on its page into a new window of your agent program, in the same folder. The agent then waits for work, and uses no model while it waits.

Some agents only answer questions and need no window. There it says "admin starts it when needed".

On the same page you can put it on trial: then each of its next results waits for your yes.

## 5. Give out work

Press "New task" on **Today**, and say in your own words what you need. The first line becomes the name of the task. Say also what done looks like, and where the result goes, such as `reports/week-48.md`. Choose who does it. Tick "I want to see it first" if it shall wait for you. Then press "Ask for it".

With that tick, the result waits under **Today**. Say yes, and it stands in its place. If you say no with a reason, the agent gets the work again with your words. Without the tick, it goes to its place at once and stands under "New".

To ask something about a page, open it and write below "Questions". The answer stands there. You can put it into the page, or make work of it. If the agent has no window of its own, admin starts it. The page warns you if admin is not there.

## 6. See what happened

**Today** shows what needs your yes, what agents ask, and what others did since you last looked. What you did yourself is no news to you. **Journal** shows who did what, the newest first. All files that came in together are one line, such as "Brought in 173 pages from the folder".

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
