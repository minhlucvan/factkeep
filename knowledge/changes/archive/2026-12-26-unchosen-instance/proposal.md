# Depth by name where nobody chose the instance

## Why

The depth of tasks follows the name and the instance of an agent. Many MCP clients send no name for their instance, so the server gives a new random one for each claim. Then nothing connects the task that an agent finished with the one it asks for next, and it starts at depth 0 each time. The limit of 10 never stops it.

## What Changes

- `Who` says whether the caller chose the name of its instance. The default is that it did not.
- If it did not, the deepest task that any instance of that agent worked on in the last 24 hours counts.
- If it did, nothing changes.

## Impact

- Specs: agent-tasks
- Crates: team, cli. In the server every caller counts as one that did not choose, until the server says so itself.
