# An agent hands in a document without a task of ours

## Why

Some teams keep their tasks in another program. Their agents use our facts and documents over MCP, and never claim a task here. Such an agent can write a fact, but the tool for documents, `push`, refuses it: it asks for a claim. We met this on 26 December 2026, in a trial with a program that gives out tickets.

A closer look the same day showed three things:

- **There is a way, and nobody is told.** The tool `write` stores a document if its value has our own shape for one. No description says so. The agent also has to guess that shape.
- **Only the tool asks for a claim.** The team behind it takes a document without one, and `factkeep artifact put` uses that.
- **Such a document rests on nothing.** With a task, it rests on the inputs of the task. Without one, nobody says what it was made from, so it never becomes stale. The note that comes with it is lost.

The last point is the one that matters. A report that looks current after its price has moved is what Factkeep is there to prevent.

## What Changes

[write-documents-like-artifacts](../write-documents-like-artifacts/proposal.md) has taken what a document rests on, and asks for it only over MCP: look there first.

- **`push` works without a claim,** for documents and facts. All other ends of a task stay with a claim.
- **The agent says what each document rests on.** A new document without a task is refused until it does. It can say that it rests on nothing.
- **The note is kept** with each version that was handed in without a task, so a person can see which work it was for.
- **Who holds a task here must still name its claim.** Else its work would be missing from the task.

What it makes is `proposed` and waits for a person, as always. The rights, scopes, locks and names that belong to Factkeep hold as for any other push.

## Capabilities

### Modified Capabilities

- `mcp-over-http`: `push` without a claim
- `agent-tasks`: what a document rests on without a task, and the claim that was forgotten

## Impact

`crates/team` owns the rule, and `crates/server` the tool. One shape gets one optional field: `Made` says what it rests on. No new tool, setting, crate or dependency, and nothing stored changes its form.

**The descriptions of the tools take 9,997 of the 10,000 characters allowed.** The limit stays, so other words must become shorter first.

## Not in this change

- A store without a server. Its MCP server has no tool for documents, and `factkeep artifact put` does this there.
- Files and folders over MCP. A document is text, as with a task today.
- A link from a document to a ticket of another program that Factkeep understands. The note can name the ticket in words.
- `rests_on` in `factkeep artifact put`. It has the same gap, and can use the same field later.
