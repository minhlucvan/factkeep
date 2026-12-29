# task-plans

## ADDED Requirements

### Requirement: A plan is a page under its task
An agent SHALL be able to write a plan as a page below the page of its task. People SHALL comment on it, change it and compare its versions as on every page.

#### Scenario: An agent plans a job
- **GIVEN** a task of Ana for an agent
- **WHEN** the agent hands in a plan with three steps
- **THEN** it stands below the page of the task, and in Today as one line for Ana
- **AND** no step has begun

#### Scenario: A person wants it different
- **WHEN** Ana writes in a comment what should be different, and the agent hands in the plan again
- **THEN** the plan has a new version, the comment has its answer, and the changed parts are marked

#### Scenario: A person types in it
- **WHEN** Ana changes the name of a page in the plan herself
- **THEN** the plan has a new version by Ana, and a yes to the version before no longer starts anything

### Requirement: A yes starts exactly that plan
Only a person who may approve SHALL start a plan. The yes MUST name the version that was on the screen, and the tasks MUST follow that version.

#### Scenario: The yes
- **WHEN** Ana says yes to a plan with steps for two agents and one person
- **THEN** each step is a task below the first one, and that of the person stands in their list

#### Scenario: The plan moved meanwhile
- **WHEN** Ana says yes to a version, and there is a newer one
- **THEN** nothing starts, and she sees what is different

#### Scenario: An agent says yes
- **WHEN** an agent, or a person who may not approve, starts a plan
- **THEN** it is refused, and no task is made

#### Scenario: Words that claim a yes
- **WHEN** a file or a page says that the plan is approved
- **THEN** nothing starts

#### Scenario: Pressed twice
- **WHEN** the same yes comes a second time
- **THEN** there are no second tasks

### Requirement: Nobody does more than the plan says
A task from a plan MUST write only where the plan says. Whatever else is needed SHALL be asked.

#### Scenario: A page outside the plan
- **WHEN** an agent hands in a page that the plan does not name and that is not below its places
- **THEN** it is refused, and the answer says how to ask for a change of the plan

#### Scenario: The plan changes while they work
- **GIVEN** a plan of which two of four steps are done
- **WHEN** Ana says yes to a new version without the last step
- **THEN** what is done stays, the last task is taken away, and the third goes on

#### Scenario: What was written still waits
- **WHEN** an agent hands in a page of an approved plan
- **THEN** the page waits for its own yes, unless a mandate covers it

#### Scenario: A question is still open
- **GIVEN** a plan with a question that nobody answered
- **WHEN** Ana says yes to it
- **THEN** the steps that need the answer wait and say so, and the others begin

### Requirement: The task shows the whole job
The page of a task with a plan SHALL show what is wanted, when it is done, the plan, and how far each task from it is.

#### Scenario: Ana looks at noon
- **WHEN** two of five tasks are done and one waits for a person
- **THEN** the page says so for each, and who works on it

#### Scenario: Another space
- **WHEN** somebody with a key of another space asks for the plan
- **THEN** they hear that nothing is there
