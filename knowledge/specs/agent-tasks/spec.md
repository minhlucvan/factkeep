# agent-tasks Specification

## Purpose

Tasks that agents and people ask for, claim, finish and follow, so that a team can work at the same time without losing or repeating anything.

## Requirements

### Requirement: One instance holds a task
A task SHALL be claimed by at most one instance at a time, in every store and from any number of programs. Without a named task, the claim SHALL give the oldest task that is ready and that this caller may do.

#### Scenario: Many instances want one task
- **GIVEN** one open task
- **WHEN** 50 instances claim at the same moment
- **THEN** one gets it, and the others hear that nothing is ready

#### Scenario: Many instances share the work
- **WHEN** 20 instances claim and finish 100 tasks at the same time
- **THEN** each task is finished once

#### Scenario: A named task is taken
- **WHEN** someone claims a task by name that another instance holds
- **THEN** the refusal says who holds it and until when

#### Scenario: A task is for another agent
- **GIVEN** a task for one agent, and a younger one for anyone
- **WHEN** another agent claims
- **THEN** it gets the younger one, and cannot claim the first by name

### Requirement: A claim ends by itself
A claim SHALL end at its time. Whoever holds it MUST name it in every change. If another instance took over, a late change MUST be refused and nothing of it written.

#### Scenario: An instance stops in the middle
- **GIVEN** a claim that ended and a second instance that then claimed the task
- **WHEN** the first instance pushes late
- **THEN** it is refused, nothing it sent is stored, and the second one can finish

#### Scenario: Programs are killed
- **GIVEN** several programs that work through chains of tasks in one file
- **WHEN** some of them are killed while they hold a task, and their claims end
- **THEN** every task is finished once, and no change to a shared fact is lost

#### Scenario: Nobody took over
- **GIVEN** a claim that ended a moment ago, and nobody else who claimed the task
- **WHEN** its instance pushes
- **THEN** the work is accepted

#### Scenario: A claim is renewed
- **WHEN** an instance renews its claim before the end
- **THEN** nobody else can claim the task after the old end, and the older claim is refused

### Requirement: Tasks come after others
A task SHALL be ready only when every task it comes after is done. The claim SHALL then hold the exact version of each input, and the outputs of the tasks before it.

#### Scenario: A sequence
- **GIVEN** a task that comes after another
- **WHEN** the first is done and gave an artifact
- **THEN** the second is ready, and its claim names that artifact at its exact version

#### Scenario: A fan-out
- **WHEN** 199 tasks are asked for together with one that comes after all of them
- **THEN** the last one is ready only when all 199 are done, and gets all their outputs

#### Scenario: Tasks wait for each other
- **WHEN** a request holds tasks that come after each other in a circle
- **THEN** it is refused, the circle is named, and no task is made

#### Scenario: A task before it was dropped
- **WHEN** a task is dropped that another comes after
- **THEN** the other one waits for a person, who can let it go on without the first

#### Scenario: The input moves before the next claim
- **GIVEN** a claim that took the newest version of an input and ended without a result
- **WHEN** the input gets a new version and someone else claims the task
- **THEN** the new claim holds the new version, and an input whose version was given stays

### Requirement: The same reason makes one task
Two requests with the same reason SHALL make one task.

#### Scenario: The same reason comes twice
- **WHEN** many instances ask for a task with the same reason at the same moment
- **THEN** one task exists, and each of them hears its key

### Requirement: A lock keeps others out
Two tasks that lock the same key MUST NOT be claimed at the same time.

#### Scenario: Two tasks lock one key
- **GIVEN** two ready tasks with the same lock
- **WHEN** two instances claim at the same moment
- **THEN** one gets a task, and the other one only after the first is finished or its claim has ended

#### Scenario: Someone else had the lock meanwhile
- **GIVEN** an instance whose claim ended, and another task that locked the same key since
- **WHEN** the first instance pushes
- **THEN** it is refused

### Requirement: Brakes stop work that runs on
After three claims without a result, a task SHALL wait for a person. A task made by a task SHALL be one deeper, to a depth of at most 10. One task SHALL ask for at most 200 others.

#### Scenario: A task fails three times
- **WHEN** three claims of a task end without a result
- **THEN** nobody can claim it until a person answers

#### Scenario: Tasks make tasks
- **WHEN** a task at depth 10 asks for another, or a task asks for more than 200 in all
- **THEN** it is refused, and says that a person must decide

#### Scenario: An agent hides where a task comes from
- **WHEN** an agent that holds a task asks for another without naming the one it holds
- **THEN** it is refused

### Requirement: A push is all or nothing
A push SHALL write artifacts, facts, the state of the task and new tasks in one commit, or nothing.

#### Scenario: Two artifacts moved
- **GIVEN** a push with three artifacts, of which two got a new version since they were read
- **WHEN** it is sent
- **THEN** it is refused, both are named with their versions, and nothing is written

#### Scenario: Work leads back to its sources
- **WHEN** a task with an input is finished with an artifact
- **THEN** the artifact rests on the claimed version of the input, names the task, and is stale as soon as the input moves

#### Scenario: A push ends a task and asks for the next
- **WHEN** a push holds an artifact, a fact that rests on it, the end of the task and a new task
- **THEN** all are in one commit, and the new task names the old one as the one that asked

#### Scenario: Bytes are missing
- **WHEN** an artifact names a file that was not sent
- **THEN** the push is refused and nothing is written

### Requirement: Rights are checked for every way in
Reading SHALL need the role `read`, working `work`, and answering `approve`. A name below `agents/` MUST NOT get more than `work`. What is written with less than `approve` MUST be a proposal.

#### Scenario: An agent claims to be more
- **WHEN** a caller with an agent's name and the role `approve` or `manage` answers for a task
- **THEN** it is refused

#### Scenario: A reader writes
- **WHEN** a caller with the role `read` claims, asks for a task or pushes
- **THEN** it is refused

#### Scenario: An agent changes an accepted fact
- **WHEN** an agent pushes a new value, or only another status, for a supported fact
- **THEN** the new version is proposed, and the accepted one stays in the history

#### Scenario: A push reaches for what is not its own
- **WHEN** a push names a key below `sys/`
- **THEN** it is refused

### Requirement: A person answers for a task that waits
An instance SHALL be able to end its claim with a question. Only a person with the role `approve` can let the task go on, or drop it.

#### Scenario: An agent asks a person
- **WHEN** an agent asks a question about its task, and a person answers
- **THEN** nobody can claim it in between, and the next claim shows the question and the answer

#### Scenario: An agent gives up
- **WHEN** an agent gives a task back with a note, or drops it
- **THEN** another one can claim it and reads the note, or nobody can claim it again

### Requirement: Everyone sees where the work stands
A caller SHALL see its inbox and outbox, each task with its versions and its whole chain, every task by how far it is, and what changed after a commit. What another program wrote SHALL be in the next answer.

#### Scenario: An agent looks at its inbox and outbox
- **GIVEN** an agent that holds one task, could claim another, asked for a third, and made an artifact
- **WHEN** it asks for its inbox and its outbox
- **THEN** each of the four is where it belongs, and no other agent's work is

#### Scenario: Someone follows a task
- **GIVEN** a chain of tasks
- **WHEN** someone asks for the one in the middle
- **THEN** they see its versions with who wrote them, every task above it and every task below it

#### Scenario: The board has many tasks
- **WHEN** someone reads the board page by page
- **THEN** each task is on one page, and the counts are of all tasks

#### Scenario: Someone watches
- **WHEN** someone asks what changed since the commit they saw last
- **THEN** they get what is new once, with who wrote it

#### Scenario: Another program works on the same store
- **GIVEN** two programs with the same SQLite file
- **WHEN** one adds, claims or finishes a task
- **THEN** the next answer of the other shows it
