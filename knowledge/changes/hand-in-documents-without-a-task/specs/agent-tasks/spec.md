# agent-tasks

## ADDED Requirements

### Requirement: A document says what it rests on
Over MCP, a new document that belongs to no task SHALL name what it rests on, or say that it rests on nothing. With a task, what it names SHALL be added to the inputs. A source that is not there MUST be refused.

#### Scenario: The sources are forgotten
- **WHEN** an agent pushes a new document over MCP without a task and does not say what it rests on
- **THEN** nothing is written, and the refusal shows how to say it, also for a document that rests on nothing

#### Scenario: A document is changed
- **GIVEN** a report that rests on a price
- **WHEN** an agent pushes a new version without a task and names no sources
- **THEN** the new version rests on the same version of the price
- **WHEN** it names another price
- **THEN** the next version rests only on that one

#### Scenario: A task and one more source
- **GIVEN** a task with a price as its input
- **WHEN** its agent pushes a report that also names a plan
- **THEN** the report rests on the price at the version of the claim, and on the plan

#### Scenario: A source is not there
- **WHEN** an agent names a source that was never written, or a version of it that does not exist
- **THEN** nothing is written, and the refusal names it

#### Scenario: The answer was lost
- **WHEN** an agent sends the same push without a task a second time
- **THEN** no second version is written, and it hears at which version the document is

### Requirement: Work without a claim leaves nobody's rules
A push without a claim SHALL be refused while its agent holds a task, and the refusal SHALL name that task. A push without a claim MUST NOT write what another task has locked, or a key that belongs to Factkeep.

#### Scenario: An agent forgets its claim
- **GIVEN** an agent that holds a task with the scope `price`
- **WHEN** it pushes a report without the claim, inside that scope or outside
- **THEN** nothing is written, and the refusal names the task

#### Scenario: Another copy has the task
- **GIVEN** two programs with one key, of which one holds a task
- **WHEN** the other pushes a report without a claim, and each has said which copy it is
- **THEN** the report is written
- **WHEN** neither has said it
- **THEN** it is refused, and the message says how a program names itself

#### Scenario: Someone works on the document
- **GIVEN** a task that has locked `reports/may`
- **WHEN** another agent pushes `reports/may` without a claim
- **THEN** it is refused and names that task

#### Scenario: An agent writes a decision as a document
- **WHEN** an agent pushes a document below `sys/` without a claim
- **THEN** it is refused, and nothing of the same push is written

#### Scenario: Someone else was first
- **WHEN** an agent changes a document without a claim, and it has moved since it was read
- **THEN** nothing is written, and the refusal says which version is the newest
