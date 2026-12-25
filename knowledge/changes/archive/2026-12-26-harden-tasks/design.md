# Design

## Context

The findings of the review of `add-tasks`, the decisions of the owner's lead session on them, and the needs of the web app.

## Goals / Non-Goals

**Goals:** each finding has a test that failed before. **Non-Goals:** priorities, moving a lock from one task to another, and locks on a whole folder.

## Decisions

- **Only a decision counts as an approval, never the status `supported`.** A person who pushes an artifact has not approved it. If approving wrote a new version, everything that rests on the old one would become stale at that moment.
- **The last decision about a version counts.** A later refusal takes it back. A later version with the same content and the status `wrong` or `superseded` does so too.
- **An agent that was never approved can still claim,** and works without instructions of its own. Otherwise an agent that proposes its first folder would lock itself out. If every approval was taken back, it cannot claim.
- **A decision counts if its author is a person and no agent.** On a server the key proves that.
- **A claim that would end more than 240 minutes from now has ended.** Five minutes are allowed on top, because two computers never have exactly the same time. Without them, the longest claim could be taken away at once.
- **An agent may push without a task.** It needs a place for its own notes. Locks protect what must be protected, and versions protect the rest.
- **A lock is for one exact key.** The version of the lock, or that there is none, is part of what the commit expects. So no lock can be taken between the look and the write.
- **A task without a named origin follows from the last task that this agent holds or finished in the last 24 hours.** It counts for the depth only. The finished task cannot count it any more, so an agent may have at most 1,000 unfinished tasks that it asked for.
- **Many who ask at the same moment share one reading.** One reads what is new, and the others wait for it.

## Risks / Trade-offs

- [An agent that finishes a task and asks for the next one, ten times within a day, is stopped] → that is what the brake is for, and a person can go on.
- [Two requests at once can pass the limit of 1,000 by one request] → it is a brake, not a wall.
- [A store with facts that nobody can read names them in every answer] → few, and somebody has to repair them.
