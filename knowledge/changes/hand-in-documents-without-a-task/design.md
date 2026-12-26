# Design

## Context

`Push` already has an optional claim. The tool `push` in `crates/server` demands it, and `crates/team` takes what a document rests on from the inputs of the task. Without a task, a changed document keeps the sources of its version before, and a new one gets none.

## Who may do it, and what holds

| Question | Answer |
| --- | --- |
| Who | Every key that may `work`. A key with `read` does not get the tool |
| What it becomes | `proposed`, and it waits for a person on the board and in the inbox. Also with the key of a person, only a decision approves it |
| Another's document | A new version, with the version that was read. If it moved, nothing is written |
| Scope | An agent that holds no task has none, as with `write` today. One that holds a task in a scope cannot leave it this way |
| Locks | What another task has locked is refused |
| `sys/` | Refused, so no decision and no task can be written |
| Instructions, such as `agents/writer`, and `how-we-work` | They can be proposed. They count when a person has approved them, as with a task |

## Decisions

- **`push` without `held`, and no new tool.** An agent that has a document looks for the tool with documents. Rejected: a tool `put`, because each tool costs every agent words in every session, and there is no room. Rejected: describing the hidden shape in `write`, because agents would then write documents past the checks of `push`, also for tasks that they hold.
- **`rests_on` must be there for a new document without a task, and may be empty.** Each entry is a key, or `key@3` for version 3, as in `write`. Rejected: leaving it optional, because an agent that forgets it hears nothing, and nobody ever learns that the report is old. Reversed if real agents answer the refusal with an empty list: then the demand only costs a round.
- **A changed document keeps its sources if none are given.** That is how it is today. If they are given, they replace the old ones.
- **With a task, the inputs still count.** `rests_on` adds to them and takes none away.
- **Whoever holds a task must name it.** If this copy of the agent holds a task, a push without the claim is refused, and the refusal names the task. Today the missing field is the reminder. A program that does not say which copy it is may be any of them, so there one open claim of that name is enough to refuse. The message says that the header `X-Factkeep-Instance` tells copies apart.
- **The note becomes the text of each version.** It must be there, as with a task. Rejected: `evidence`, because that is where a value was read. A document has no text today, so nothing is replaced.
- **`done`, `used` and tasks that follow still need the claim.** The team refuses the first two already.
- **`write` still takes a document in our own shape.** Stores without a server have no other tool, and closing it is a change of its own.
- **Words first, then the feature.** The new parts need about 200 characters. The example in `facts` of `push` and the text of `held` are the first to shorten. A small run with real agents compares before and after, because these words teach how a task ends.

## Risks

- [An agent with a task forgets its claim more often, because the field is no longer required] → the refusal above, a scenario, and the run with real agents.
- [Agents fill the board with documents that nobody asked for] → they can do that with facts today. Each version names its agent, whose login ends in one place. No new brake before it happens.
- [An agent names sources that it did not use, or forgets one] → no check can see that. A person sees the sources beside the document before approving it.
- [The answer to a push is lost, and the agent sends it again] → it hears that the document is there, and at which version. No second version is written.

## For the owner

1. **Must a new document say what it rests on?** The plan says yes. It costs an agent one more try if it forgets, and it is the only way that such a report can become stale.
2. **Is it right that a program without a name of its own is refused while another copy holds a task?** The plan says yes. The other way loses work without a word.
