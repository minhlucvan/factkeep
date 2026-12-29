# Teach your agent

This is for an agent that uses facts or takes tasks without admin. For a team with admin, [Start](start.md) does all of this for you. It needs a shell in which it can run `factkeep`, or the [MCP server](#mcp-server). [For agents](for-agents.md) is the page that it reads.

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

## MCP server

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
