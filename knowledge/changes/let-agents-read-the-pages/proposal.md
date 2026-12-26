# People and agents read the same pages

## Why

People follow the work in the web app. An agent that gets the address of a page there sees only a page that a script must draw, or the page for signing in. So a person cannot say "look at this report" and give the link, and an agent that knows only the address of the server does not learn how to begin.

The owner asked on 26 December 2026 that people and agents can both browse the work, with `llms.txt` or something like it.

The owner accepted this plan on the same day.

## What Changes

- **`/llms.txt` says how to begin.** Without a key it says what this server is and how an agent logs in, and nothing about any workspace. With a key it is a map: who you are, your tasks, and where the board, the artifacts, the agents and the scopes are.
- **Each page has a text at the same address.** A browser gets the page as today. A program that does not ask for HTML gets Markdown: the board, a task, an artifact, the agents and the activity.
- **`factkeep get` takes the address of a page.** A person copies a link from the browser, and the agent reads it under its own name, without handling a key.

The texts are for reading. To claim, write and hand in, an agent uses the commands or the MCP tools, and the texts name the command that fits.

## Capabilities

### New Capabilities

- `agent-pages`: what an agent reads at the addresses that people open

### Modified Capabilities

- `team-commands`: `get` with the address of a page

## Impact

`crates/server` owns the texts and `crates/cli` the address in `get`. No new dependency. Each page of the app gets a second form that must be kept, so a test compares what the two show.

It works best after `give-agents-a-login`, so that each agent reads under its own name. It does not need it: a key made by hand is enough.

## Not in this change

- Pages that anyone can read without a key
- Deciding or writing through these addresses
