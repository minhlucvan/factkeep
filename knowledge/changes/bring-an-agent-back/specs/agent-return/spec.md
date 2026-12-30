# Spec Delta

## Purpose

How a person brings an agent back into a new window, what comes along, and what the copy that was replaced may still do.

## ADDED Requirements

### Requirement: The new window gets the open work
When a person replaces a running copy of an agent, the new window SHALL hold the tasks that the old copy held, from the moment in which the new window came in. Before that, nothing MUST change.

#### Scenario: The agent of yesterday
- **GIVEN** a copy of an agent that holds a task and was last heard an hour ago
- **WHEN** a person brings the agent back and pastes the line into a new window
- **THEN** the new window holds the task at once, and it is no new try

#### Scenario: Nobody pasted the line
- **WHEN** a person asks for the line and no window runs it for ten minutes
- **THEN** the old copy still holds its task and writes as before, and the line no longer works

#### Scenario: The line is used twice
- **WHEN** a second window runs the same line
- **THEN** it is refused, and the first window keeps the work

#### Scenario: The old copy finished first
- **GIVEN** a line that was not pasted yet
- **WHEN** the old copy hands in the task, and then a new window runs the line
- **THEN** the result stays, and the new window hears that the task is done

### Requirement: The old window gets a clear sentence
A copy that was replaced SHALL write nothing more as this agent. The refusal MUST say who brought the agent back, when, and that what was not handed in is still in its folder. It MAY still read.

#### Scenario: The old window wakes up
- **GIVEN** a copy that was replaced
- **WHEN** it hands in a result, claims a task, writes a fact or answers a message
- **THEN** nothing is written, and it reads who replaced it, when, and where its own work still is

#### Scenario: The old window reads
- **WHEN** a copy that was replaced reads a page
- **THEN** it gets the page

### Requirement: Copies that work at once on purpose go on
Only the copy that a person chose SHALL be replaced.

#### Scenario: Two copies at work
- **GIVEN** two copies of an agent that hold one task each
- **WHEN** a person brings back the one, and names it
- **THEN** the other keeps its task and hands it in as before

#### Scenario: Nobody was chosen
- **GIVEN** two copies of an agent that were heard lately
- **WHEN** a person asks for the line without saying which one it replaces
- **THEN** they get no line, and see both with what each holds and when it was last heard

### Requirement: Each window has a name of its own
Each window in which a person starts an agent SHALL get a name that no other copy has, also if its program gives its windows none, and also if it replaces nobody. This name MUST count more than the one in the folder of a task.

#### Scenario: Two windows of a program without names
- **GIVEN** a program that gives its windows no names, and an agent that a person started in two of them
- **WHEN** both take the same task
- **THEN** the first one has it and the second one is refused, and a command in the folder of the task works without the name too

#### Scenario: Two windows in one folder
- **GIVEN** a program that gives its windows no names, and an old window in the folder of the task that it pulled
- **WHEN** a new window runs the line in the same folder, and then both hand in
- **THEN** the new one can, and the old one is refused

#### Scenario: The new window forgets its name
- **WHEN** the new window runs a command without its name
- **THEN** it is refused like the old copy, and it reads that it has to set its name

#### Scenario: The next window
- **GIVEN** that the windows without a name on a computer were replaced
- **WHEN** a person starts the agent there once more in the ordinary way
- **THEN** it has a name of its own and can write

#### Scenario: The old window is cleared
- **GIVEN** a window of Claude Code with the hook, whose copy was replaced
- **WHEN** the person types `/clear` in it
- **THEN** it is still refused

### Requirement: Only a person who answers for the agent does this
Bringing an agent back SHALL need a person who may say yes in the space, or through whose login the replaced copy came in.

#### Scenario: Somebody else tries
- **WHEN** an agent, a reader, or a person who only writes and did not log that copy in asks for the line
- **THEN** it is refused, and it says who can

#### Scenario: Another space
- **WHEN** a person of one space names an agent of another space
- **THEN** it is refused as if that agent did not exist

### Requirement: What was not handed in is never claimed to be there
The page and the order of the new window SHALL say what was handed in, and that more can lie on the computer of the old copy.

#### Scenario: Half of the work
- **GIVEN** a copy that handed in one of two drafts
- **WHEN** a new window takes its place
- **THEN** its order names the one draft, and says that other work may still be on the old computer

#### Scenario: The folder of the task is here
- **GIVEN** a new window in the folder of the task that the old copy pulled
- **WHEN** it takes its place
- **THEN** it works on in that folder, and every file in it stays as it was

### Requirement: The page says only what the server knows
The app SHALL say when a copy was last heard. It MUST NOT say that a window is closed or that an agent works, if it does not know that.

#### Scenario: Silence since yesterday
- **GIVEN** a copy that was last heard yesterday at 18:20
- **WHEN** a person opens the page of the agent
- **THEN** it says that it was last heard then, and offers to bring it back
