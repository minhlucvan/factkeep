# Design

## Context

A task is a fact, so versions, history and "one of two writers wins" exist already. What is missing is the rule for who may do what and when, and speed.

## Goals / Non-Goals

**Goals:** no task is lost or done twice, over any store and with several programs; a claim below 100 ms with 100,000 finished tasks. **Non-Goals:** a scheduler, priorities, and messages without a task.

## Decisions

- **The store decides, the index only suggests.** Each write names the versions it was built on. A wrong or old index can cost a retry, and never gives a task twice.
- **`Store::changed` has a ready body.** It follows from the four calls, so a store need not write it and [[D-one-store-contract]] holds. The ready body reads everything. SQLite answers from the order of its rows, without a new file format. Rejected: a journal fact that every commit adds to, because then all writers wait for each other.
- **What has to do with time is worked out, not written.** An ended claim, a task stopped by a brake and a task after a dropped one are found by the rule when someone looks. So nothing has to run in the background.
- **A claim that ended can still push if nobody took over.** The version of the task and of its locks shows that. Throwing the work away would help nobody.
- **The limit of 200 counts every task that one task asks for.** The count is kept in the asking task, so two requests at once cannot pass it.
- **An agent that holds a task must name it when it asks for more.** Else the depth would start at 0 again and the brake would not hold.
- **An output does not rest on an input that the same task changed.** Else two documents that were edited together would make each other stale at once.
- **The task is named as evidence of its outputs, not as a source.** A task gets new versions after the push, and would make its own outputs stale.
- **A name below `agents/` never gets more than the role `work`,** whatever the caller says. The server checks it too, and both must fail before an agent can approve.
- **Facts and artifacts of a push go through the same planning as every other change** (`Facts::prepare`), so links inside a push work and no rule exists twice.

## Risks / Trade-offs

- [Many instances want the oldest task at once] → each tries the next one after a conflict. Tested with 50 threads.
- [The clocks of two computers differ] → a claim may end early or late by that much. The version still protects the result.
- [The first question after a start reads the whole store] → once for each program. Measured.
- [The ready body of `changed` reads a whole vault for each question] → a vault suits a small team. How slow has not been measured. A team should use SQLite.
