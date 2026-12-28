# A manual that an agent can look things up in

## Why

An agent over MCP reads what every tool says in each session. So that text is limited to 10,000 characters for all tools together, and nearly all of them are used. Each new feature needs words there, and then something else must become shorter. An agent that does not know how a call looks has to guess, and each wrong guess costs it a call.

The owner said on 28 December 2026: agents can have a tool to look up the docs, instructions, tool descriptions and examples, like a manual.

## What Changes

- **A new tool `manual`.** Without a topic it lists the topics, each with one line. With one it gives that page.
- **A page for each tool:** what it is for, each field, an example that works, and the usual mistakes with what to do instead.
- **Pages for whole jobs,** such as doing a task from start to end, writing a fact with its source, or answering a question on a page.
- **A refusal names the page that helps,** when a call has a wrong form.
- **The short words of the tools stay** for what an agent must know before it calls. Examples and rare fields move into the manual.

## Capabilities

### New Capabilities

- `agent-manual`: what an agent can look up about Factkeep itself, and why it can trust it

### Modified Capabilities

None. The promise `mcp-over-http: The tools are few` stays as it is, with its limit.

## Impact

- **Owner of the change:** `crates/mcp`, which the team server and the local server both use. No new import rule and no new package
- **Not in it:** the rules of a team. These stand in handbooks, playbooks and pages, and `map` shows them
- **Goes with:** part 18 of `describe-properties`, the words of the tools. Both change the same texts, so one session does both
