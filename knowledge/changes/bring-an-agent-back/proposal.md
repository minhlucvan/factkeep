# A person brings an agent back into a new window

## Why

An agent in a window is gone when its window is: the computer was closed, the conversation was left, or nobody knows any more where it ran. On 30 December 2026 the owner asked for one step that brings the agent of yesterday back, with its work.

The code of 0.3.0, read on the same day, does this only in part:

- **The new window waits.** A claim belongs to one running copy. Another one gets the task when the claim ends, after 30 minutes or more.
- **The old window goes on.** Nothing tells it that another one took its place, except for the one task that it lost.
- **The server knows only when an agent was last heard,** not which of its windows that was.

## What Changes

- **"Bring it back"** on the page of an agent gives one line to paste. When the new window has run it, and not before, that window has the open work.
- **The copy that it replaces writes nothing more** as this agent, and reads one clear sentence that says why. It can still read.
- **Other copies go on.** Who lets two work at once on purpose sees both, and chooses which one is replaced.
- **What was not handed in is named as such:** the page and the new window say that it can still lie on the other computer.
- **The page says "last heard yesterday, 18:20",** and never that a window is closed.

## Capabilities

### New Capabilities

- `agent-return`: how a person replaces a running copy of an agent by a new window, what comes along, and what the old copy may still do

### Modified Capabilities

None

## Impact

- **Owner:** `crates/team` for handing the claim on, `crates/server` for the copies that it heard and for the refusal, `crates/cli` for the line, and later `web/app/agents`
- **Stored shape:** a claim can name the copy that it came from, and an agent the copies that were replaced. An older program must not lose this, so `PROTOCOL` may have to go up. Task 1.1 finds out

## Not in this change

- **Agents that a runner starts.** They have Stop and go on by themselves.
- **Copying files from the old computer.** The server cannot reach it.
- **The look.** The owner has not approved the drawing yet.
