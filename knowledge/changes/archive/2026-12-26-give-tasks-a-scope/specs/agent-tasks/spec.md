# Spec Delta

## ADDED Requirements

### Requirement: A task has a place
A task SHALL be able to name a scope. A task that comes from the work of another SHALL get its scope, unless it names one. A scope below `sys` MUST be refused. A task without a scope SHALL work as if there were none.

#### Scenario: Work is divided
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent asks for three tasks: one without a scope, one for `prices/energy` and one for `reports`
- **THEN** the first has the scope `prices`, and the others have what they name

#### Scenario: A scope is not for tasks
- **WHEN** someone asks for a task with the scope `sys/reviews`
- **THEN** it is refused before anything is written

#### Scenario: The board shows one scope
- **WHEN** someone asks the board for the scope `prices`
- **THEN** it gives the tasks of `prices` and of all below it, and not those of `prices-old`

### Requirement: A claim brings what applies
A claim SHALL name the pages `how-we-work` of the workspace, of each scope above the task's, and of its own, in this order. Of each it SHALL give the newest approved version, or if none is approved the newest one, marked as not approved. The task SHALL keep these versions. A result MUST NOT become stale because a page changed.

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

### Requirement: Work stays in its scope
While an agent holds a task with a scope, what it writes SHALL be in that scope. The refusal MUST name the key and the scope, say how to ask for a task in another one, and write nothing.

#### Scenario: A push reaches outside
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent pushes `prices/energy` and `reports/may` together
- **THEN** nothing is written, and the error names `reports/may`, `prices` and the way out

#### Scenario: An agent leaves out its claim
- **GIVEN** an instance that holds a task with the scope `prices`
- **WHEN** it writes `reports/may` without naming the claim, by a push or as a plain fact
- **THEN** it is refused in the same way

#### Scenario: An instance holds two tasks
- **GIVEN** an instance that holds a task for `prices` and one for `reports`
- **WHEN** it writes a fact in each without naming a claim
- **THEN** both are written

#### Scenario: Another instance is free
- **GIVEN** an instance that holds a task with a scope, and another instance of the same agent that holds none
- **WHEN** the other one writes elsewhere
- **THEN** it is written, as a proposal

#### Scenario: Work is handed to another scope
- **GIVEN** a claimed task with the scope `prices`
- **WHEN** its agent pushes a result and a new task for `reports` together
- **THEN** both are written in one commit
