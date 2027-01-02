# Talk to agents from anywhere, and lose nothing that was said

> **Paused by the owner on 1 January 2027.** No chat is built now; the canvas adds none. Nothing here is built until the owner asks for it again. See [[D-a-canvas-over-the-ledger]].

## Why

The owner, on 29 December 2026: "a universal way of agent communication is some smart scope resolving and we can call an agent or a team everywhere and talk to them, hand tasks to them, so that we can communicate to them by chat and they can work and comment to the pages and do the real works". Then: "but we are losing conversations".

**The talk is stored today, and nobody can read it in one piece.** An answer about a page stands under that page. Words to an agent of DeepAgent stand in its inbox, and the answers in its outbox. A job is a task, and the reason of a no stands at its result. Whoever asked the same agent on five pages has to remember the five pages.

## What Changes

- **One box from anywhere,** with `H` or a button: write first, then choose an agent or a team, as a question or as a job.
- **What "this" means comes from where one is,** and the box says it before one sends.
- **Each agent and each team has one conversation with a person:** questions, answers, jobs, what became of them, and the reason of a no.
- **It is a way to read what is there, and no new store.** A message in it *is* the comment under the page, or the task.
- **New answers are a number at Agents,** and what was said can be found.
- **First of all, a gap in the rights is closed:** a question gives an agent words of a page that is closed to it. No page can be closed yet, so nothing leaks today.
- **Last, and by itself, teams:** a page says which agents belong together and who leads.

## Capabilities

### New Capabilities

- `agent-conversations`: talking to agents and teams from anywhere, and all that was said in one place

### Modified Capabilities

None that is archived. `page-threads` and `agent-messages` keep what they promise.

## Impact

- **Owner of the change:** `crates/team` for the conversation, `web/app` for the box
- **Needs:** the box and the search of tasks from `use-by-keyboard`, threads, and kinds of pages
- **Nothing stored changes its form,** except one small value for each person, which says up to where they read

## Not in this change

- Agents that write to each other. They work together through tasks and facts, as [[D-agents-share-the-ledger]] says
- Talk between people without a page
- An agent that remembers what was said on other pages, see the limits in the design
- A chat in front. The page stays in front, as the owner approved

The owner said "do design", and then "Fix the gap now", so part 0 is built. The rest is a plan. Building it waits for their word, and in which release it comes is not decided.
