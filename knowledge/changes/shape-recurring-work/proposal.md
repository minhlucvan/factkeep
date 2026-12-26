# Work that comes again has a routine

## Why

A software team has work that comes again and again: watch a change (PR), fix it, review it, test the whole path, write the weekly report. Today someone must write each of these tasks by hand, or a script does it, with its own words each time. Nobody sees which version of the words was used, who looks after them, or whether the results are any good. If the script runs on, it fills the inbox of people who are already the bottleneck.

The owner named this gap on 26 December 2026: agents, their workplace, skills and scripts need someone who manages them, and the team shapes the kinds of task for its own project.

The owner accepted this plan on the same day. Building waits for the two changes named under Impact, and for the owner's word.

Others see the same need. In one study of recurring agent tasks on GitHub, [78% of those watched for at least 120 days were still being changed in month 4](https://arxiv.org/abs/2609.27263). That shows upkeep. It does not show that the tasks help, and we found no measurement of that.

## What Changes

- **A routine is an order form.** It says what to do, what done looks like, when to stop and ask, which agent it is for, what should start it, and which person looks after it. It lies in the scope it is for.
- **Only a version that a person approved makes tasks.** The task names that version, so a later change does not reach work that is running.
- **Starting names a thing and an event,** such as change 41 and its version 3f2c. The same event makes one task, however often it is reported.
- **What comes from outside stays apart.** The title of a change or the words of an alert are given to the agent as text to read, not as part of its instructions.
- **Who fixed it does not review it.** A routine can name others whose agent must not do this one for the same thing.
- **It stops by itself.** It makes no new task while too many of its results wait for a person, or after five refused results in a row.
- **One list shows all routines** with owner, version, record, and why one has stopped.

In talk these are "task shapes". The glossary already uses "shape" for how a projection writes facts, so the word here is **routine**.

## Capabilities

### New Capabilities

- `routines`: work that comes again, from its approved text to its record

### Modified Capabilities

None. A task without a routine works as before.

## Impact

- **Owner of the change:** `crates/team`. The value is in `crates/contract` and the rules without storage are in `crates/core`. Then `cli`, `mcp`, `server`, and a page in `review`. No new import rule and no new dependency
- **Needs first:** `give-tasks-a-scope` and `learn-playbooks`. The first says where a routine lies. The second brings the record that is counted from decisions
- A kit with the five routines above, for an invented project

## Not in this change

- **A scheduler, or anything that watches GitHub.** The CI, a timer of the computer, or later a connector starts a routine with one command
- **Limits outside Factkeep.** A routine can say "write to that branch only", but only the rights of the agent at the code host enforce it. The guide says so
- **Work that needs several roles.** That is a team play, step 2 in [[D-agents-learn-in-two-minds]]
- **Skills, scripts and the workplace as things of their own.** Skills and scripts already lie in the folder of an agent, which has versions and approval. For the workplace, the kit only shows a file that describes it
- **Counting merged changes as a success.** That needs the connection to the code host
