# Playbooks run in a scope

## Why

Work that several agents and people do together, such as winning a customer or developing a feature, is written today as a list of tasks, by hand, each time. Nothing says which protocol was followed, who must say yes before the next step, or which processes contributed to an offer. A task that comes after another starts when that one is done, even if no person has looked at the result.

The owner accepted the design on 26 December 2026: [[D-playbooks-are-processes]].

## What Changes

- **What an agent learned is called a tip.** The value, its folder, the commands, the page and the guides change their name. Nothing is released, so no old name stays.
- **A playbook is the template of a process,** in the scope where it applies. It names its steps, who does them, and which kinds of artifacts it works on.
- **A run is one use of it in one scope.** It makes all its tasks in one commit, from the approved version, and keeps that version.
- **A step can need a yes.** The next one waits for the decision of a person. A no opens the step again, with the words of the person.
- **A person can skip a step or stop a run,** with a reason.
- **Each version of an artifact says which run it came from.**
- **A scope has a page** with its goal, its artifacts and its runs, and an agent that manages it.
- **An event can start a run.** One event makes one run, and a playbook stops by itself when too much waits.

## Capabilities

### New Capabilities

- `playbooks`: the template, where it applies and its record
- `runs`: from the start to the last step
- `scope-pages`: the goal of a scope, its artifacts, and the agent that manages it

### Modified Capabilities

None in the archived specs. The plan `learn-playbooks` is not archived yet, and its capability is renamed to `tips` in part 1.

## Impact

- **Owner of the change:** `crates/team`. The shapes are in `crates/contract`, the rules without storage in `crates/core`. Then `cli`, `mcp`, `server`, and pages in `review`. No new import rule and no new dependency
- **It replaces** the plan `shape-recurring-work`, which was accepted and never built. Its rules are in part 6
- **Limits that are nearly full:** the descriptions of the MCP tools and `help.txt`. Other words become shorter first. The limits stay

## Not in this change

- Branches in a playbook, such as "if the price is above 5,000". A person skips the step
- A playbook inside a playbook. The agent that manages the scope starts a second run
- Sending anything to a customer, or to any place outside Factkeep
- Drawing the steps with the mouse
