# Hand over a page

## Why

The owner decided on 30 December 2026 that each piece of work has a page, and that handing work to the team means handing over this page. A first drawing gave the handbook and the work a layout of their own. The owner asked: "why the handbook page not use the current page blocks and layout for easier editing".

So we tried it in the app as it is. Steps, a table for a decision, a box that warns, an example that opens, links, pages inside and a list of what must be true at the end: a normal page holds all of it, without new code. Four things are missing.

A trial shows why they matter. Agents wrote the same letter for customers, three times in each way, and 12 points were checked in each letter:

| What the agent had | Points passed, of 36 |
| --- | --- |
| Two sentences | 19 |
| Two sentences, and it asked what it liked | 25 |
| Two sentences, and it was told what to ask about | 33 |
| A page with why, for whom, examples, what must not happen, and when it is done | 35 |

## What Changes

- **Work is a normal page.** A task that a person makes in the app opens as its page, with the editor of every page. The small window for a task goes away.
- **Hand over.** While a person writes the page, no agent can take it. One press gives it to the team, exactly as it stands. The page asks for no agent.
- **The page is the order.** Today an agent gets the page of a task as information only, and just the first words of the task count.
- **It can follow a page of the handbook.** The page of the work says which one, and an agent gets its approved version.
- **"Done when" belongs to each piece of work.** The boxes of the handbook page are copied into the page of the work. An agent says beside each what it saw.
- **An agent asks before it begins,** in one go, with answers to press. The answers become part of the page.

## Capabilities

### New Capabilities

- `work-pages`: a page that is handed over as work, what it follows, what must be true at the end, and the questions before it begins

### Modified Capabilities

None that is archived. `tasks-for-people` in the change `give-tasks-to-people` keeps its promises. Only the small window is replaced by the page.

## Impact

- **Owner of the change:** `crates/team`. The shapes are in `crates/contract`, and `web/app` shows them. No new crate and no download
- **Needs first:** the change `plan-before-the-work`, part 1, which touches the same files. It brings a message as work, a plan as a page, and handing a task from one agent to another
- **Stored tasks keep their form.** New fields are optional. A task from before counts as handed over
- **0.2 cannot open** a space in which a task has the new fields, as with other parts of 0.3

## Not in this change

- **A layout for the handbook.** It is pages
- **A table that decides by itself.** People and agents read the table. The change `decide-with-tables` is about more
- **A check that two rules disagree,** or that a deadline does not say from which day it counts. These were weak points in the trial with three real workflows, so it is worth a change of its own
- **Work with several steps and a signature.** That is `follow-a-page`, and it stays as it is
