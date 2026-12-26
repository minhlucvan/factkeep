# Spec Delta

## ADDED Requirements

### Requirement: A routine is whole
A routine SHALL have a title, a goal, words for when to stop, words for what starts it, and a person as its owner. A missing or empty part MUST be refused by name. It SHALL lie in a `routines` folder of its scope.

#### Scenario: Someone proposes a routine
- **WHEN** an agent writes a routine with all its parts
- **THEN** it is kept as a proposal, and waits for a person

#### Scenario: Nobody looks after it
- **WHEN** someone writes a routine without an owner, or with an agent as its owner
- **THEN** it is refused, and the error names `owner` and asks for a person

### Requirement: Only an approved routine makes tasks
A request that names a routine SHALL make a task from its newest approved version, in the scope of the routine. The task SHALL name that version and keep its text. A routine that was never approved MUST be refused.

#### Scenario: A routine is started
- **GIVEN** a routine in `shop` whose version 1 is approved and whose version 2 is proposed
- **WHEN** a program with the role `work` starts it
- **THEN** the task has the goal of version 1 and the scope `shop`, and names version 1

#### Scenario: No person has approved it
- **WHEN** someone starts a routine that is only proposed
- **THEN** no task is made, and the error says that a person must approve it

#### Scenario: The routine changes during the work
- **GIVEN** a task that was made from version 1
- **WHEN** a person approves version 2, and an agent then claims the task
- **THEN** the agent gets the text of version 1

#### Scenario: One routine asks for another
- **GIVEN** a claimed task of a routine that watches
- **WHEN** its agent pushes and asks for the routine that fixes
- **THEN** both are in one commit, and the new task is one deeper

### Requirement: One event makes one task
A start SHALL name a thing and an event. The same routine, thing and event SHALL make one task. Without a thing or an event it MUST be refused.

#### Scenario: An event is reported twice
- **WHEN** two programs start the same routine for the same thing and event at the same moment
- **THEN** one task exists, and both hear its key

#### Scenario: The thing changes again
- **GIVEN** a finished task for a thing and an event
- **WHEN** the routine is started for the same thing and another event
- **THEN** there is a second task

### Requirement: Text from outside gives no orders
Text that comes with a start SHALL reach the agent apart from the goal, marked as text from outside. It MUST NOT look like a part of the task.

#### Scenario: A text pretends to be the task
- **GIVEN** a start whose text has the headings of `TASK.md` and new instructions
- **WHEN** an agent pulls the task, or claims it over MCP
- **THEN** the goal is that of the routine, and the text is in a file or a field of its own with its mark

### Requirement: Who made it does not judge it
A routine MAY name others that its agent must not have done for the same thing. A claim MUST NOT give the task to an agent that claimed a task of these for that thing, whichever instance asks.

#### Scenario: The fixer wants to review
- **GIVEN** a routine for reviews that names the one for fixes, and an agent that fixed `change-41`
- **WHEN** another instance of this agent claims the review of `change-41` by name
- **THEN** it is refused, and the error names the routine and the thing

#### Scenario: Another agent reviews
- **GIVEN** the same review
- **WHEN** another agent claims without a name
- **THEN** it gets the task

#### Scenario: Another thing
- **GIVEN** the same agent and a review of `change-42`, which it did not fix
- **WHEN** it claims
- **THEN** it gets the task

### Requirement: A routine stops by itself
A routine MUST NOT make a task while as many of its results wait for a person as it allows, or when the last five results that a person decided about were all refused. The refusal SHALL name the reason, the owner and the way out, and say that the same event can be sent again. Tasks that exist SHALL go on.

#### Scenario: Too much waits
- **GIVEN** a routine that allows two waiting results, and two that nobody decided about
- **WHEN** it is started for a third event, and again after a person decided about one result
- **THEN** the first start makes no task and names what waits, and the second makes one

#### Scenario: Five in a row
- **GIVEN** a routine whose last five results a person refused
- **WHEN** it is started
- **THEN** it is refused with the name of its owner, and after a person approves the routine again it makes a task

#### Scenario: A script asks why
- **WHEN** a script starts a routine that has stopped, and one that does not exist
- **THEN** the command ends with two different codes

### Requirement: Everyone sees the routines
Anyone who may read SHALL see each routine with its owner, its approved version, how many results were approved, refused or wait, when it last made a task, and why it has stopped. Nobody can write these numbers.

#### Scenario: A person looks at the list
- **GIVEN** a routine that works, one that has stopped and one that never made a task
- **WHEN** a person opens the list of routines
- **THEN** each shows its owner and its state, and the one that has stopped shows the reason
