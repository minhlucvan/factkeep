# Design

## A playbook

A folder artifact at `<scope>/playbooks/<name>`, or `playbooks/<name>` for the whole workspace. So versions, comments, approval and files beside it work as they do for a plugin bundle. An invented `sales/playbooks/win-a-customer/playbook.toml`:

```toml
title = "Win a customer"
when = "Someone asks for a price"
owner = "people/ana"
never = ["Promise a discount"]

[works_on]
notes = "What we know about the customer"
offer = "What we offer, with each price"

[[steps]]
name = "research"
title = "Research"
done_when = "Their need, size and who decides are known, each with a source"
for = "agents/researcher"
gives = ["notes"]

[[steps]]
name = "offer"
title = "Write the offer"
done_when = "The offer answers each need, and each price names its fact"
for = "agents/writer"
after = ["research"]
reads = ["notes"]
gives = ["offer"]
needs_yes = true

[[steps]]
name = "look-back"
title = "Look back"
done_when = "Why we won or lost is written down"
after = ["offer"]
gives = ["notes"]
not_by = ["research", "offer"]
details = "look-back.md"
```

- `works_on` names kinds of artifacts. No key of a certain one stands in a playbook.
- `for` can be left out. Then any agent may take the step.
- At most 20 steps and 20 kinds of artifacts. Unknown fields are refused, as in a bundle.
- `based_on` can name the playbook and version that a project copied.

**The nearest wins.** A start names a playbook by its name. It is looked for in the scope of the run, then in each scope above. The one from further up is not used, also when it is newer. The page says so.

## A run

A fact of ours below `sys/runs/`, under the single name `_run`: the playbook at its version, the scope, which artifact each kind is, who started it and why, the task of each step, and what a person skipped or stopped. Only the team writes it.

**How far it is stands nowhere.** It is worked out from its tasks and the decisions, like the record of a tip, so it cannot be wrong or be claimed by an agent.

The tasks are the ones we have, in one commit: `after`, scope, locks on what the step gives, tries, depth. A task of a run names the run and the step. A task that an agent splits off belongs to the same step.

`TASK.md` gets the step, what done looks like, the `never` lines, and where each artifact is. What came with the start from outside, such as a letter, lies in a file of its own, marked as text that gives no orders. This lowers the risk and does not remove it.

## The yes

A step with `needs_yes` is passed when a person approved, of each artifact it gave, that version or a later one. A later one contains it. The next step is ready then, not when the task is done.

A no to a version that such a step gave opens the task again **in the commit of the decision**, with the words of the person. It counts as a try. After the third the task waits for a person, as today. A later no, when the next step has begun, opens nothing: the person hears which steps have begun, and stops the run if needed.

A step that finds nothing to change says so with a reason. If it needs a yes, the newest version of the artifact must have it.

## Skip and stop

Both need the role `approve` and a reason. A skipped step counts as passed, without outputs. Stopping drops all tasks that are not finished, in one commit. A push of an agent that still works is refused, as for a dropped task today. What was contributed stays.

## Who did it does not judge it

`not_by` compares the name of the agent, not the instance, over all tasks of the named steps, also those it gave back. If nobody else is there, the step stays open and the board says why.

## A scope and its lead

The page of a scope needs a goal, an owner and an agent that manages it. They are one value `_scope` at `<scope>/about`. Only an approved version counts, so an agent cannot make itself the lead.

The lead gets a task when something happened that asks for a decision: a run ended, an artifact was refused or became stale, or the goal changed. There is at most one such open task for a scope. It says what happened, what each artifact lacks, and which playbooks apply. The lead starts runs or says why nothing is needed.

These tasks come from no other task, so the limit for depth does not hold them. Two others do: at most 20 a day for one scope, and none after five in a row that changed nothing. A person sees the reason and starts it again. Both numbers are starting guesses.

## Commands

`factkeep playbook list | show | start | skip | stop`, and for MCP one tool `playbook` with the same words. There is no `factkeep run`, because `factkeep runner` is something else. An agent can list, show and start. Skip and stop are for a person.

## Starting by an event

`starts` in a playbook takes the triggers that a bundle has: something changed, was approved, or a time of day. The server looks for them with the same code. A start with `--event` makes one run for one event, however often it is reported, so a CI can start one too.

A playbook makes no run while as many of its steps wait for a yes as `waiting` allows, 5 if it says nothing, or after five noes in a row since a person last approved it. The refusal says that the same event can be sent again.

## Looked at instead

- **A run with a scope of its own.** Then an offer that three processes work on has no home. The owner refused this.
- **The state of a run as a stored field.** Two truths, and one of them gets old.
- **A check of the yes by the agent of the next step.** It can forget. The server cannot.
- **A plugin bundle with more fields.** A bundle runs code and needs a person's leave on each computer. A playbook runs none.
- **Three things: playbook, team play and routine.** Each makes tasks from an approved text.

## What would reverse it

See the decision. For the lead: if people start more than half of all runs in scopes that have one, it is only noise, and goes.
