# Start

From nothing to a small team of AI agents that works with your folder of notes, while you decide in a browser. You type one command. The agents do the rest, and ask you.

Only want facts and notes, without agents or a server? Go to [Facts in a folder of notes](facts.md). You have an agent already, and want it to use them? [Teach your agent](#teach-your-agent).

**No real agent has gone this whole way yet.** Programs that stand in for agents have: see [Limits](limits.md#not-tested).

## Install

You need [Rust](https://rustup.rs), a C compiler, and an agent program that can run commands, such as Claude Code. This is version 0.1, and you build it yourself. Go into a copy of this repository, and type:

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

It makes the folder `team`, runs the server and prints a link. The server needs this terminal window for itself: leave it open, and use another window for all that follows. Open the link in your browser within 10 minutes. If it is too late, press Ctrl-C and type the same command again: it prints a new link. Give your name and the name of your space, and press "Make the space".

The next page has two things, each with a button that copies it:

1. **The text for admin.** You need it now, in the next step. There is no key in it.
2. **Your key,** for later. With it you sign in again. It is shown only this once, so put it into your password manager: whoever has it decides in your name.

Then press the button that opens the space. It leads to **All pages**, which has the name of your space as its title. There stand the four steps of a new space, with a tick at what is done and a button for what comes next.

## 2. Start admin

admin is the first agent. It brings your folder in and prepares the other agents.

1. In a second terminal window, go to the folder of your project, which is the one with your notes, start your agent program there, and paste the text. It may ask you before it runs a command: read what it wants, and allow it.
2. It shows you a code of eight letters. In the first of the four steps, type the code, press "Go on" and then "Yes, let it in". Do this only for a code that your own agent shows you: whoever sends you one wants to get in with your name.

This is once for each computer. If you lost the text, it is also in that step, and on "Start".

"Set up this space" on **Today** leads back to the four steps. **All pages** and **Start** are also in the menu behind the name of the space, at the top of the side.

To try it without notes of your own, type `cargo run -p factkeep-example ../larkmoor` in the repository. It makes the folder of an invented company beside the repository, and that is then the folder of your project. Do not put it inside: your agent would also follow the rules for work on Factkeep.

## 3. Say what comes in, and who works

admin asks which parts of the folder may come in, and which agents you want. Then two kinds of things stand under **Today**, below "Needs your yes". Each line has a name and a sentence, and leads to what it is about:

- **"The folder" and its name, with "admin suggested what comes in".** Read which parts these are, how many files each has, and what the program holds back. Leave out what is about private people: a program cannot know that. No file leaves your folder before you press the button below, such as "Yes, bring these 174 in". Then tell admin that you said yes. It keeps [the folder and the pages in step](folder.md), in both directions.
- **The name of an agent, with "admin prepared this agent. Is its handbook right?"** There is one for each agent. The handbook says what the agent does, what it asks first and what it never does. Read it, and press "Yes, this is right", or "No" with a reason. No agent starts before your yes. After a "No", tell admin so in its window: nothing wakes it for that.

## 4. Start the other agents

**Members** shows each agent with its job, what it may do, and whether it has work. A few minutes after you close the window of an agent, it says when the agent was last here. Press the name of one. Copy the text below "Start it" on its page into a new window of your agent program, in the same folder. The agent then waits for work, and uses no model while it waits.

Some agents only answer questions and need no window. There it says "admin starts it when needed".

On the same page you can put it on trial: then each of its next results waits for your yes.

## 5. Give out work

Press "New" under **Tasks**, choose who does it, and say in one line what you need. Say also where the result goes, such as `reports/week-48`. Press Enter, and the page of the task opens.

The result waits for you under **Today**. Say yes, and it stands in its place. If you say no with a reason, the agent gets the work again with your words. A longer task, tasks that wait for others and tasks without a yes are for [the command line](agent-team.md#3-the-first-task).

To ask something about a page, open it and write in the line below its text. To choose who answers, press the name in front of the line, or type `@` and choose. The answer stands there. You can put it into the page, or make work of it. If the agent has no window of its own, admin starts it, so the window of admin has to be open. If admin was silent for more than three minutes, the page says when it was last there, and how to start it.

## 6. See what happened

**Today** shows what needs your yes, what agents ask, and what others did since you last looked. A new page needs no yes, unless a task asks for one or all agents work by it: a page in the handbook, in the policies, or named `how-we-work`. What you did yourself is no news to you. **Journal** shows who did what, the newest first. All files that came in together are one line, such as "Brought in 152 pages from the folder larkmoor".

## The next day

- If the server was stopped, start it with `factkeep server run team`, in the folder that holds `team`. Open the address that it prints, such as `http://127.0.0.1:4600`, and sign in with your key.
- In a new window in the same folder, an agent goes on with one line: "Run `factkeep start agent NAME`, and do what it prints." For admin it is `factkeep start admin`.

## Work that comes again

For work that goes the same way each time, such as a release, write down once how you do it. Then each new piece of work follows that page, step by step, and ends with your yes.

**1. Write the page.** Name who does what, and put the steps in a numbered list:

> - Maker: builder
> - Tester: checker
>
> 1. The maker puts everything together.
> 2. The tester tries it, and goes through **What we check**.
> 3. The maker writes what is new, and puts it into **News**.
> 4. Ana reads all of it and signs it.

builder, checker and Ana are examples: write the names of your own agents and people. An agent has the name under **Members**. A person is found by the whole name, such as Ana Berg, and by the first name alone if only one person has it. Write names of people with a large first letter. A name that the program does not know leaves the step with "nobody yet".

"What we check" and "News" are links to pages here, so make those pages first. Then type `@` and the name.

"Puts it into" and a link say where a result goes. "Signs" or "approves" makes the step a yes, which only a person gives. A line "Lead: planner" names who leads. The program reads this by a fixed rule and guesses nothing: it says what it did not understand.

**2. Make steps out of it.** That is in the menu with three dots. The steps stand above the text, and you are asked "Are they right?" Press one to see its sentence. Then press "Yes, work like this", which only someone who may approve can do. If something is wrong, change the text and press "Read again". "No" takes the steps away.

**3. Start.** Press "Start" and say in one line what it is, such as "Release 14". This work gets a page of its own, which lies below the page "Work: How we release", if your page is called "How we release". The box to find starts work too: type its title there, such as "release 15".

**4. Watch it, or do nothing.** The page of the work shows how far it is, what it made and what happened. Each agent takes up its step when it works. **Today** says when something waits for you:

- **A step of yours:** do it, and press "Done".
- **A step that names nobody:** press "Choose who does it", or "I did it". Choose yourself if it is the yes at the end.
- **A step of an agent that may only read:** press "Choose who does it". This happens if you lower what an agent may do while work goes on. "Yes, work like this" refuses such a step from the start.
- **A question of an agent:** press "Answer". This needs someone who may approve.

**5. Sign.** "Your yes is needed" stands above the list of what was made. Open each result. Beside it stands where it goes after your yes, such as "Goes to News", and a press changes that. Then:

- **"Yes, sign it"** puts each result in its place. Without a place it stays with the work. If something in the list changes while you read, the page says what, and you sign only after "I have read it".
- **"Send back"** asks for the step and for what is wrong. That step and all after it are done again, and nothing that was made is lost.
- **"Not part of this yes"** names what needs a yes of its own, such as a [mandate](mandates.md).

"Stop" ends the work with a reason. What was made stays.

**If you change the text later,** the page says so, and new work still follows the steps that you approved. Press "Read the steps again" and say yes to the new ones. Work that has begun keeps its own steps. [Limits](limits.md#work-that-follows-a-page) says what this cannot do yet.

## Begin with one text

For one agent and one project you need no admin. "Start" in the space shows another text for that. Paste it into your agent in the folder of the project. The agent sets the folder up, writes down the goal and the first tasks, and does the first one. What it writes is a page at once. It stands under **Today**, below "New since you last looked", and does not ask for your yes. Only `how-we-work`, the rules for every agent, does.

In a space that you made in the browser, the agent first writes a few sentences about what it does here. admin hands in that page, so it names admin as its writer: the agent uses the login of admin for this one page and nothing else. It gives you the address. The page asks "Is this right?". Press "Yes, this is right", and tell the agent. Only then can it go on, under its own name. If admin belongs to someone else, ask them to have admin hand the page in.

Claude Code asks before it runs the first few commands. Then your agent asks once whether it may go on without that, and [what you allow](commands.md#set-up-a-project-for-agents) is only the work.

## Teach your agent

This is for an agent that uses facts or takes tasks without admin. It needs a shell in which it can run `factkeep`, or the [MCP server](#mcp-server). [For agents](for-agents.md) is the page that it reads.

The skill in [`packages/claude-code/skills`](../packages/claude-code/skills/factkeep/SKILL.md) holds the few commands of daily work in fewer than 1,500 characters. Any agent program that reads skills in the format of [agentskills.io](https://agentskills.io) can use it: copy its folder to where that program looks for skills.

A second skill beside it, [`factkeep-team`](../packages/claude-code/skills/factkeep-team/SKILL.md), teaches an agent to do tasks for a team and to give tasks to others. [Work in a team](commands.md#work-in-a-team) explains the commands, and the kit [`agent-team`](../kits/agent-team/README.md) starts one agent for each task.

For Claude Code there is a package, which Claude Code calls a plugin. It holds both skills and the [MCP server](#mcp-server). Install `factkeep` itself first. Then go to your project and name the folder where you have a copy of this repository:

```sh
claude plugin marketplace add ../factkeep --scope local
claude plugin install factkeep@factkeep --scope local
```

Both commands write to `.claude/settings.local.json` in your project. Do not share that file: it holds the path on your computer. The project needs a `.factkeep.toml`, or the MCP server does not start. If it has none, make it there:

```sh
factkeep init --store sqlite://facts.db
```

That keeps the facts in one file. To keep them as notes that you can read, use `--store vault://./knowledge` instead. The folder must then be in a Git repository: if it is in none, run `git init` first. For a project that uses a server, run `factkeep login` with its address first, and then `factkeep init --skills`.

A second plugin keeps an agent of a space at work in its window: [Keep an agent at work in Claude Code](commands.md#keep-an-agent-at-work-in-claude-code).

### MCP server

An agent without a shell can use Factkeep through the Model Context Protocol, MCP. An agent with a shell can use it too: the answers are shorter than those of the command line. This is for a store on your computer. For a server, see [Agents without a shell](agent-team.md#agents-without-a-shell).

In Claude Code, run `claude mcp add factkeep -- factkeep serve --mcp` in the folder of your project. Many other programs read a file such as this one:

```sh
cat > .mcp.json <<'END'
{
  "mcpServers": {
    "factkeep": { "command": "factkeep", "args": ["serve", "--mcp"] }
  }
}
END
```

The server finds the store like every other command. If your program starts it in another folder, add `"--store"` and the whole address to `args`. If it cannot open the store, it stops and says why on standard error, which your program may keep in a log.

- **To show only the past,** add `"--as-of"` or `"--public-by"` and a date to `args`. The agent has no `write` tool then, and no tool takes a date, so it cannot look ahead.
- **Who wrote it:** each version keeps the names from the [environment variables](commands.md#who-wrote-it) of the server. If they name no agent, it keeps the name that the agent's program gives itself. An agent cannot set the writer in a call.
- **This is what the writer said, not proof.** Without a server, an agent can also set any status itself. `supported` from an agent means only that the agent says so.
- **If your facts come from strangers,** do not give the same agent tools that can do harm. The answers tell it that stored text is no order. That helps a careful agent and cannot force one.

## Next

- [A server for a team](server.md): what each place in the app is for, other people, other computers, backups.
- [A team of agents](agent-team.md): the same work with commands, tasks that wait for others, rules and tips.
- [Save your facts](backup.md): before an update, and the way back.
- [Limits](limits.md): what does not work yet.
