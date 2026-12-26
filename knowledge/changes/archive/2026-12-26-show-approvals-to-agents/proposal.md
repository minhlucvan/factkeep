# Agents see what a person approved

## Why

A person approves a fact, and the agent that reads it next is not told. `get` over MCP still says `proposed`, and nothing else. So the agent cannot tell a checked price from a guess, which is the main thing it should learn from a shared memory. The command line shows the approval, and [the limits](../../../../docs/limits.md) name this gap. We met it on 26 December 2026, when agents of another program read a price that a person had just approved.

`review` already promises that an answer about a fact names who approved it. MCP does not keep that promise.

A second gap makes the first one dangerous to close alone. On a store without a server, an agent can write a decision with the MCP tool `write`. In a trial it approved its own price, and `check` then said that nothing needs attention. The design of the MCP server says that no tool may be able to do that. If approvals became visible first, agents would trust such a decision.

## What Changes

- **An approval stands beside the status.** `find`, `get` and `explain` say that this version is approved, and by whom. `get` and `explain` also give the words that came with it.
- **The answer says whether the name is proved.** A server knows who approved. A store without one only knows what was said.
- **`read` and the inputs of a claimed task say it too,** for exactly the version that they show. There a refusal is named as well.
- **No MCP tool writes a decision,** with a server or without, no matter whose key it uses. Comments stay possible.

The status does not change: `proposed` is what the author said, and the approval is what a person said.

## Capabilities

### Modified Capabilities

- `mcp-server`: approvals in the answers, and no tool that decides
- `mcp-over-http`: decisions in `read` and in the inputs of a task

## Impact

`crates/mcp` owns the answers for facts and the refusal, and `crates/server` those for `read` and tasks. `crates/team` says what was decided about a version, `crates/app` loads the words of an approval, and `crates/cli` tells `crates/mcp` whether the store proves names. No new crate, dependency or import rule, and no change to what is stored.

An answer gets longer only for a fact that is approved. The descriptions of the tools do not grow: they take 4,902 of the 5,000 characters allowed.

## Not in this change

- Approving over MCP. A person does that in the app or on the command line.
- Decisions in `history`, version by version.
- Decisions that a program writes without MCP on a store without a server, such as with `factkeep add`. [The limits](../../../../docs/limits.md) name that already.
- Documents without a claimed task. The same trial showed that gap, and it needs a plan of its own.
