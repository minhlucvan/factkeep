# Spec Delta

## MODIFIED Requirements

### Requirement: A claim brings what applies
A claim SHALL name the pages `how-we-work` of the workspace, of each scope above the task's, and of its own, in this order. Of each it SHALL give the newest approved version, or if none is approved the newest one, marked as not approved. A version that a person refused MUST NOT be given. The task SHALL keep these versions. A result MUST NOT become stale because a page changed.

#### Scenario: Rules come from above
- **GIVEN** approved pages for the workspace and for `prices`, and a page for `prices/energy` that an agent proposed
- **WHEN** an agent claims a task with the scope `prices/energy`
- **THEN** it gets the three in this order, and only the last is marked as not approved

#### Scenario: A page has a newer proposal
- **GIVEN** a page whose version 1 is approved and whose version 2 is proposed
- **WHEN** an agent claims a task in its scope
- **THEN** it gets version 1

#### Scenario: A page changes after the work
- **GIVEN** a finished task and its approved result
- **WHEN** a page that applied gets a new approved version
- **THEN** the result is not stale, and the task still names the version that applied

#### Scenario: A page cannot be read
- **WHEN** an agent claims a task whose page cannot be read
- **THEN** it is refused with the reason, and the agent gets another task if it named none

#### Scenario: A person refuses a page
- **GIVEN** a page whose versions 1 and 2 are proposals
- **WHEN** a person refuses version 2, and then version 1 too
- **THEN** a claim after the first refusal gets version 1, and one after the second gets no page

## ADDED Requirements

### Requirement: A task is no way out of a scope
An agent that chose no name for its instance, and holds a task with a scope, MUST name its claim or a scope when it asks for a task. While an agent holds a task with a scope, it MUST NOT be able to claim a task that it asked for from that one and that lies outside. Its inbox SHALL leave such a task out.

#### Scenario: An agent asks without its claim
- **GIVEN** an agent that chose no name and holds a task with the scope `prices`
- **WHEN** it asks for a task and names neither its claim nor a scope
- **THEN** nothing is written, and the error says to name the claim or a scope

#### Scenario: An agent hands work to itself
- **GIVEN** an agent that holds a task for `prices/energy` and asked from it for one for `prices`
- **WHEN** it claims the new task, by name or as the oldest
- **THEN** it does not get it, and learns which task to finish first

#### Scenario: The work was handed over
- **GIVEN** the same two tasks
- **WHEN** another agent claims the new one, or the same agent does after its first task is over
- **THEN** it gets it
