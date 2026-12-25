---
id: D-agents-learn-in-two-minds
type: decision
date: 2026-12-26
status: proposed
title: Each agent learns in its own vault, and only what proved itself reaches the shared mind
---

# Each agent learns in its own vault, and only what proved itself reaches the shared mind

## Decision

Proposed to the owner on 26 December 2026, and changed the same day after reading the owner's own vaults. Nothing is built before the owner accepts it.

**Knowledge must lie on the path of the work.** A note that waits to be read changes nothing. So what an agent learned comes with the task, is named in the result, and is graded by what happened.

Three things are kept. The first exists.

| Thing | What it says | How it ends |
| --- | --- | --- |
| Fact | One claim, its evidence, and the day to look again | On that day a task appears: confirm it, or mark it stale or wrong |
| Question | What we want to know, the test, and the line that ends it. Both are written before the result | Confirmed or refused. A refused one stays, so nobody tries it again unknowingly |
| Playbook | When it applies, what to do, why it works, when not to use it, its record, and the line that ends it | It moves up or down by its record |

**There is no store of lessons.** A mistake or a correction becomes a task, and that task is done only when a playbook, a check or the agent's own folder has changed, or when someone wrote why nothing changes. An insight becomes a question with a test, or it ends on its day.

## The two minds

| Status of a playbook | Who gets it with a task | How it gets there |
| --- | --- | --- |
| Shadow | Only the agent that wrote it, all its instances | The agent writes it at a push |
| Trial | Every agent whose task fits it, marked "on trial", with its record | It helped in at least three tasks, by at least two different agents, and its end line was not crossed |
| Proven | The same, before those on trial | A person approves that exact version |
| Retired | Nobody. It can be found, with the reason | Its end line was crossed, or a person stopped it |

- **Trial is counted, not approved.** An agent still never accepts anything. A person can approve or stop a playbook at any time.
- **"Helped" needs a judge other than the agent:** a person approved the result, or a check that the task named has passed.
- **What a person says starts higher.** "Always name the source" becomes a playbook with the person's words as evidence, and is proven as soon as that person confirms it. It always wins over what was learned.
- **An agent's own vault is not secret.** Whoever has a key of the workspace can look it up. What must be secret needs its own workspace. Nothing learned crosses an account: [[D-accounts-stay-separate]].

## The loop of one task

1. **Claim.** The task comes with at most five playbooks that fit it, and with refused questions on the same subject.
2. **Work.** The agent can search for more.
3. **Push.** The result names the playbooks and facts it used, and rests on them. A task can demand this: without a playbook, or with a number that names no fact, the push is refused and says what is missing.
4. **Judge.** The review or the check gives the outcome, and the server adds it to each record. No agent writes a record.
5. **Next.** What is due appears on the board as tasks: facts to look at again, questions to decide, playbooks to grade.

**If a fact or a playbook turns out wrong,** each result that rests on it is stale at once. This is the rule we have, and it is what stops one bad idea in a thousand agents.

**Instructions stay short.** What applies only sometimes is a playbook that comes when it applies, not one more line in a file that every agent reads every time.

## For very large work

- **Dead ends are refused questions:** what was tried, how far it got, and why it stopped.
- **First alone, then together.** A fan-out can say that its tasks start apart. They do not see each other's results until each has pushed once. Else all follow the first idea.
- **Groups, then a merge.** Agents work in groups. A task that comes after each group writes down what the others need. This uses fan-out and `after`, which exist.
- **A checked result is not a playbook.** A proof or a number says which check it passed. Someone other than its author must confirm that the check asks the right question.

## Why

The owner asked for agents that get smarter as they work, each with its own vault, and one mind for thousands. The owner's own design for one product has the same rungs, and the rules that a learned thing never overrides a stated one and is confirmed before it becomes policy.

**What the owner's own vaults show.** The owner has worked with such vaults for some time and finds them effective. Read on 26 December 2026, without changing them:

| Lives | Waits |
| --- | --- |
| Playbooks with a status and an end line, where a program refuses a decision that names none | Lessons: none in the largest vault had changed a step |
| Claims that a text must cite before it can go out: almost all are used | Insights without a test: all still open |
| Questions with an end line written first: many were refused, and stay | Facts that nothing asks for: few are linked from another note |
| Facts with a day to look again, which a daily list brings back | Template parts nobody filled in |

So it is not the note that makes an agent smart. It is the place in the work where the note cannot be passed by. This is a count of notes and links. It does not measure how much better the decisions became.

**What others found.**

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
| 1 | Playbooks and questions of one agent, the five at a claim, naming them at a push, records, and tasks for what is due | On a second round of like tasks, agents with their own vault do better than those without, for the same tokens. No playbook stays without a record |
| 2 | The shared mind and its gate | It beats own vaults only, a shared mind without a gate, and a shared folder of notes. Planted wrong playbooks do not spread |
| 3 | Starting apart, and merges of groups | On problems with a hard check, the team gets there sooner than one agent, and we state the cost |
| 4 | Conditions over facts that give a reminder at a claim, a push or a review | Reminders are used, not ignored |

The step for the first release stays as it is. This comes after it.

## Not in it

- Training a model. The agents get better notes, not new weights.
- Search by meaning. First we match on the agent, the scope and words, and measure what that misses.

## What would reverse it

Step 1 or 2 shows no gain over a shared folder of notes. Then playbooks stay plain facts that a person writes.
