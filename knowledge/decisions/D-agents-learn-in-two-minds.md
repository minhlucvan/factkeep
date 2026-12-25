---
id: D-agents-learn-in-two-minds
type: decision
date: 2026-12-26
status: proposed
title: Each agent learns in its own vault, and only what proved itself reaches the shared mind
---

# Each agent learns in its own vault, and only what proved itself reaches the shared mind

## Decision

Proposed to the owner on 26 December 2026. Nothing is built before the owner accepts it.

One new thing is stored: a **lesson**. It says when it applies, what to do, and why. It rests on the exact tasks, reviews and facts it was learned from. The rest uses what [[D-agent-teams-on-one-server]] already has.

| Level | Who is shown it | How a lesson gets there |
| --- | --- | --- |
| Own | Every instance of the agent that wrote it | The agent writes it at the end of a task |
| Tried | Every agent whose task fits it, marked "tried, not approved", with its counts | It helped in at least three tasks, by at least two different agents, and nothing speaks against it |
| Approved | The same, before tried ones | A person approves that exact version |

- **"Tried" is counted, not approved.** An agent still never accepts anything. A person can approve or stop a lesson at any level.
- **"Helped" needs a judge other than the agent:** a person approved the result, or a check that the task named has passed. The word of the agent that did the work does not count.
- **Own is not secret.** Whoever has a key of the workspace can look it up. What must be secret needs its own workspace. No lesson crosses an account: [[D-accounts-stay-separate]].

## From facts to behaviour

| Rung | What it is | Who makes it |
| --- | --- | --- |
| Fact | What happened: results, refusals with their reason, edits before an approval, failed attempts | The server, as it happens |
| Pattern | Something that held in many facts, with its counts | Code |
| Insight | A pattern beside a goal and its outcome. It is stored as a lesson | An agent proposes it |
| Behaviour | A new version of the agent's own folder | An agent proposes it, a person approves |

What a person teaches starts higher. A comment such as "always name the source" becomes a lesson with the person's words as evidence, and is approved as soon as that person confirms it. What a person stated always wins over what was learned.

## The loop of one task

1. **Claim.** The task comes with at most five lessons that fit it: own, tried and approved. The limit keeps the prompt from growing with the vault.
2. **Work.** The agent can search for more, dead ends included.
3. **Push.** The agent says which lessons it used, and may add one lesson or one dead end. The result rests on the lessons it used.
4. **Judge.** The review or the check gives the outcome, and the counts change.
5. **Fade.** A lesson that is shown often and never helps is shown less, then not at all. It is never deleted.

**If a lesson turns out wrong,** each result that rests on it is stale at once. This is the rule we have, and it is what stops one bad idea in a thousand agents.

## For very large work

- **Dead ends are kept:** what was tried, how far it got, and why it stopped.
- **First alone, then together.** A fan-out can say that its tasks start apart. They do not see each other's results until each has pushed once. Else all follow the first idea.
- **Groups, then a merge.** Agents work in groups. A task that comes after each group writes down what the others need. This uses fan-out and `after`, which exist.
- **A checked result is not a tried lesson.** A proof or a number says which check it passed. Someone other than its author must confirm that the check asks the right question.

## Why

The owner asked for agents that get smarter as they work, each with its own vault, and one mind for thousands. The owner's own design for one product has the same rungs, and the rules that a learned thing never overrides a stated one and is confirmed before it becomes policy.

| What others found | Source | What we take |
| --- | --- | --- |
| About 10,000 agents worked in groups and could talk within them. A model merged the best insights of the groups. The proof was checked in Lean. How agents kept their notes is not told, and no expert acceptance is reported | [OpenAI](https://openai.com/index/navier-stokes-solution/), its own report | Groups, a merge, a hard check |
| Success with own memory only 62, shared only 65, both 74 | [CoMem](https://arxiv.org/abs/2609.15009), table 2, one of its settings | Two minds, and three uses before sharing |
| In one setting, shared memories without such a gate did worse than no memory: 53 and 60 against 68 | the same paper, table 1 | Nothing goes to all unproven |
| Ten agents that review each other solved a problem that ten separate agents did not, for less money. Without review the key idea came at 11.2 hours, not 6.0 | [Group Evolution](https://arxiv.org/abs/2612.00750), one run each | A judge other than the author |
| A trick that fooled a weak check spread through a shared library. The last 34 of 71 problems fell to it in about 27 minutes | [Case study](https://arxiv.org/abs/2609.04170) | Someone confirms the check itself |
| In a model of search, a well-tuned single agent almost always needs less compute than a team. Free talk tends to make all ideas alike | [Meta and others](https://arxiv.org/abs/2612.15488) | Start apart, and promise speed, not savings |

These papers are new, few were repeated, and none measured a shared memory for thousands of agents. So the numbers three, two and five above are starting points to be measured.

## Order, and the proof of each step

| Step | Adds | It is worth keeping if |
| --- | --- | --- |
| 1 | Lessons, dead ends, the five at a claim, "used" at a push, counts | On a second round of like tasks, agents with their own vault do better than those without, for the same tokens |
| 2 | The shared mind and its gate | It beats own vaults only, a shared mind without a gate, and a shared folder of notes. Planted wrong lessons do not spread |
| 3 | Starting apart, and merges of groups | On problems with a hard check, the team gets there sooner than one agent, and we state the cost |
| 4 | Conditions over facts that give a reminder at a claim, a push or a review | Reminders are used, not ignored |

The step for the first release stays as it is. This comes after it.

## Not in it

- Training a model. The agents get better notes, not new weights.
- Search by meaning. First we match on the agent, the scope and words, and measure what that misses.

## What would reverse it

Step 1 or 2 shows no gain over a shared folder of notes. Then lessons stay plain facts that a person writes.
