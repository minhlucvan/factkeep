# Proposal

## Why

A team that wants to use Factkeep must today read the guides, choose a store, write settings and explain it all to its agents. In the first evaluation every agent session read a help page, and Factkeep read 48% more than plain files with a short guide. The owner asked on 25 December 2026 for a path that lets a team adopt it easily: a skill, MCP, and a ready start for a team wiki, a data pipeline and reports.

## What Changes

- **One skill** that teaches an agent the few commands it needs, so that it opens no help page. It is a plain `SKILL.md`, so any agent program that reads such skills can use it.
- **One package for Claude Code** (Claude Code calls it a plugin) that installs the skill and the MCP server together.
- **Two kits.** Each is a small working project with invented data that a team copies and changes, and a prompt that lets an agent set it up from the team's own files:
  1. **Team wiki:** pages and facts in Markdown and Git, with a check that says what no longer holds.
  2. **From data to report:** a folder of files, facts that follow their cells, formulas, `refresh` from a scheduler, and a report that rests on them and that a person approves.

The owner said on 25 December 2026: build the skill, the package and the wiki kit for 0.1. The second kit comes later.

## Capabilities

### New Capabilities

- `team-kits`: what a team can start from, and what it must do without help

### Modified Capabilities

None.

## Impact

New folders for the package and the kits, and tests that run them. No change to the crates. The wiki needs nothing new. The second kit waits for tracked folders, formulas, the review app and the report templates. Out of scope: hosting, a scheduler of our own, connectors to online services, and rights for each person or agent.
