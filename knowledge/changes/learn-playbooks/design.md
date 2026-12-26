# Design

## Where it lies

The value `_playbook`, at `<scope>/playbooks/<name>`, or `playbooks/<name>` for the whole workspace. An agent's own vault is not another place. It is every playbook that this agent wrote. So nothing moves when a person approves one, and each link to it stays right.

| Field | What it says |
| --- | --- |
| `title` | What a person calls it |
| `when` | When it applies |
| `do` | What to do |
| `why` | Why it works |
| `not_when` | When not to use it. It can be left out |
| `ends_if` | What would show that it is wrong |

All but `not_when` must have words. An empty part is refused: a form that nobody filled in helps nobody.

## Who gets it

| Standing | Given to | How it is known |
| --- | --- | --- |
| Shadow | The agent that wrote the version | No person decided about it |
| Proven | Every agent | A person approved this exact version |
| Retired | Nobody | A person refused the newest version, or five judged uses in a row did not help |

Of an approved playbook with a newer proposal, its writer gets the proposal, and all others get the approved version.

**Which five.** Playbooks of the task's scope and the scopes above it. Proven ones come first, then those that share more words with the title and goal of the task, then those with the better record, then the key. This is simple on purpose. The measurement says what it misses.

## The record

The task keeps `used`: the playbooks with their versions, as the push named them. A use counts when a person decides about a result of that task: approved is a help, refused is not. An open result counts as neither. The word of the agent counts for nothing.

The record is worked out from tasks and decisions, in the index that a team keeps already. So nobody can write it, and it cannot disagree with them.

**One result of many uses.** If a task used three playbooks, each gets the same outcome. With few uses this says little, so a record always shows its count.

## A playbook that was wrong

A result does not rest on a playbook as on a source, or each better wording would make old results stale. But if a person refuses a version, every result of a task that used it is listed for review, with that reason.

## Looked at instead

- **An artifact, as the page of a scope.** The parts must be there one by one, or nobody can give only `when` and `do` with a task.
- **A counter in the playbook.** Many agents would write one fact at the same time, and it could be wrong.
