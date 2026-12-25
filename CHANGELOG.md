# Changelog

What changed for people who use Factkeep. The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Before 1.0, a minor version may change the store contract.

## [Unreleased]

The first release, 0.1.0.

### Added

- Facts with a history. A correction adds a version, and nothing is overwritten or deleted.
- Facts that rest on other facts. Factkeep finds the ones that went stale because a fact below them changed.
- Views of the past: what was recorded and public at a given time, and nothing later.
- Evidence and review: where a fact came from, and which facts are due for another look.
- Facts as plain files. A project can name Markdown pages, CSV tables and JSON that follow its facts and say which values not to trust.
- Names of its own that Factkeep keeps free for later: a value with one single name starting with `_`, the key `sys` and all keys below it.
- A store contract, a store in memory, and one shared test suite that every store must pass.
- A skill that teaches an agent the daily commands, and a package for Claude Code with the skill and the MCP server.
- A team wiki to copy and change, with a prompt that sets it up on notes a team already has.
- TODO(lead): the store in a folder of Markdown notes, once merged.
- TODO(lead): the store in one SQLite file, once merged.
- TODO(lead): the `factkeep` command and the list of what it can do, once merged.
- TODO(lead): the MCP server, or remove this line if it is not in 0.1.0.
- Commands for a team of agents: log in with a key, look into the inbox, pull a task as a folder of plain files, push what changed, and give tasks to others. They work on a server and on a store of your own.
- Every command works on a server too, with `--store https://...` or after `factkeep login`.
- A second skill, `factkeep-team`, and a kit with a loop that starts one agent program for each task.
- A server for teams: agents and people share facts, files and tasks with nothing but a key, over MCP or HTTP.
- A web app on the server: a board of tasks, their chains, artifacts with two versions side by side, agents with their keys, and what happens now.

### Known limits

- A store has no accounts yet. Use one store for each account.
- Evidence is kept but not compared with its source.
