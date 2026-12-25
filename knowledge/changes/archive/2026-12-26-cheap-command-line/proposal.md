# Proposal

## Why

In the first evaluation (`evals/counted/2026-12-25`), agents with Factkeep answered as well as agents with plain files, but read 148% of what those read. Most of that was help pages and refused calls that a newcomer makes for good reasons:

- `factkeep get` without a key, to see everything.
- `birch/` for everything below `birch`.
- `source` and `public` in a batch, which are the names of the options of `add`.
- Two to four help pages before the first real command.

## What Changes

- `get` without a key shows every fact, and `get birch/` every fact at and below `birch`. Above 50 facts it is refused and names the command that lists them in pages.
- A slash at the end of a scope is accepted, on the command line and by the MCP server.
- A batch, and the MCP tool `write`, also take the names of the options: `source`, `quote`, `public`, `valid_from`, `valid_until`, and keys as text in `rests_on`. The names of today stay.
- `factkeep --help` is one short page with an example of every daily command, enough to work without a second page. The page of each command stays as it is.
- `--help` and `--version` with `--json` print JSON.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: the short help, and help as JSON.
- `asking`: folders of keys.
- `changing-facts`: the names in a batch.
- `mcp-server`: the same names and scopes.

## Impact

`crates/app` reads the names and the folders, so that both programs agree. `crates/cli` gets the help page. No command is added, no JSON that a command prints today changes shape, and no refusal that protects data changes.
