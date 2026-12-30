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

#### Scenario: A plan in their own words
- **GIVEN** a plan in plain sentences, without a list and without a place
- **WHEN** Ana looks at it
- **THEN** it can start, and it says in plain words what was not found and that the place of the job counts
- **AND** nobody writes at a place that she did not see before her yes

#### Scenario: A plan that nobody asked for
- **GIVEN** a job that Ana gave without asking for a plan, in a space whose handbook wants one
- **WHEN** the agent hands in a plan
- **THEN** it waits for a yes like any other, and nothing starts before

#### Scenario: A reply in a comment
- **GIVEN** a plan that waits, and an open comment on it that an agent answered with a question
- **WHEN** Ana answers there, and says that the plan is to change by it
- **THEN** her words stand in that comment, and the agent has the job again, with what was said there before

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
A task from a plan MUST write only where the plan says. Whatever else is needed SHALL be asked. A plan with a yes, or in which a person wrote, MUST stay until a person says yes when an agent throws it away, and a plan in the trash MUST start nothing.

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

#### Scenario: An agent throws the plan away
- **GIVEN** a plan with a yes, whose tasks are in work
- **WHEN** an agent throws the plan away, and Ana says no
- **THEN** the plan stands there all the time, and it and its tasks go on without another yes

#### Scenario: What lies in the page of the job
- **GIVEN** a plan that waits for a yes, and a file that Ana put into the page of the job meanwhile
- **WHEN** Ana says yes, and an agent takes a step
- **THEN** the file comes with the step, as long as this agent may read it

#### Scenario: An agent throws away a plan in which Ana wrote
- **GIVEN** a plan that waits for a yes, and in which Ana changed a sentence
- **WHEN** an agent throws the plan away, and Ana says no
- **THEN** the plan stands there all the time, and waits for its yes as before. One in which no person wrote goes at once

#### Scenario: An agent hands in a plan while the question is open
- **WHEN** an agent hands in a new version of a plan about which somebody asks whether it may go to the trash
- **THEN** nothing is written, the question still stands, and the answer says that it comes first

#### Scenario: The plan is thrown away
- **WHEN** the plan of open tasks is in the trash
- **THEN** those that nobody has begun wait for a person and say what was thrown away, and whoever has begun can finish
- **AND** nothing can be started from it, and the tasks go on once it is back

#### Scenario: A question is still open
- **GIVEN** a plan with a question that nobody answered
- **WHEN** Ana says yes to it
- **THEN** the steps that need the answer wait and say so, and the others begin

### Requirement: The team decides who does it
A person SHALL be able to give work without naming an agent. An agent SHALL be able to hand an open task to another with a reason. Neither MUST give anyone more rights than they had.

#### Scenario: No agent is named
- **WHEN** Ana sends a message without a name
- **THEN** any agent that may work there can take it, and only one does

#### Scenario: A brief without an agent
- **WHEN** Ana asks which pages would be written, and names no agent
- **THEN** any agent that may work there can suggest them, and whoever takes it is shown

#### Scenario: Ana names one
- **WHEN** her words begin with `@penna`
- **THEN** the task is for penna

#### Scenario: Another one fits better
- **WHEN** an agent that holds the task hands it to penna with a sentence
- **THEN** penna can take it, what was done so far stays, and the task shows who gave it to whom and why

#### Scenario: Handed to one with fewer rights
- **WHEN** the next agent may not write in the place of the task
- **THEN** the hand-over is refused and says so, and the task stays where it is

#### Scenario: Handed over to get more
- **WHEN** an agent hands over a task of an approved plan
- **THEN** the next one can write only where the plan says, and no page counts without its own yes

#### Scenario: Round and round
- **WHEN** a task was handed over three times and nobody gave a result
- **THEN** it waits for a person, and Today says so

#### Scenario: Files and another model
- **GIVEN** a task with files, and Ana saw that DeepSeek reads them
- **WHEN** an agent that runs on another model wants to take it or is given it
- **THEN** it is refused, and gets no word of the files

#### Scenario: Nobody takes it
- **WHEN** no agent took the task for an hour
- **THEN** one line in Today says so, and why if it is known

#### Scenario: Another agent does the step
- **GIVEN** an approved plan
- **WHEN** a step goes from one agent to another that was there already
- **THEN** no new yes is needed

### Requirement: The task shows the whole job
The page of a task with a plan SHALL show what is wanted, when it is done, the plan, and how far each task from it is.

#### Scenario: Ana looks at noon
- **WHEN** two of five tasks are done and one waits for a person
- **THEN** the page says so for each, and who works on it

#### Scenario: Another space
- **WHEN** somebody with a key of another space asks for the plan
- **THEN** they hear that nothing is there
