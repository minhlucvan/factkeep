# mcp-over-http Specification

## Purpose

The tools with which an agent that has only a key, and no shell and no files, takes part in a team.

## Requirements

### Requirement: An agent needs only its key
`/mcp` SHALL offer the tools for facts and for tasks to a client that sends a key, without a session. A key that may not write SHALL not be offered a tool that writes.

#### Scenario: A client connects with a key
- **WHEN** clients of the last two generations connect with a key
- **THEN** each lists the same tools and gets an answer, also after the server was started again

#### Scenario: A key may only read
- **WHEN** a key with `read` lists the tools and calls `write` anyway
- **THEN** no writing tool is listed, and the call is refused

#### Scenario: The tools are few
- **WHEN** an agent lists the tools
- **THEN** all of them with their descriptions take less than 10,000 characters

### Requirement: A whole task can be done with the tools
An agent without a shell SHALL be able to find a task, claim it, read its inputs, give back what it made and ask for tasks that follow. An answer SHALL carry small texts itself and say how to read the rest.

#### Scenario: An agent does a task
- **GIVEN** a task with a fact and a text file as inputs
- **WHEN** an agent claims it, pushes a document and a fact, and says that it is done
- **THEN** the claim held the texts of the inputs, the task is done, and what was made is proposed and rests on the inputs

#### Scenario: An agent has instructions
- **GIVEN** an agent whose folder has a long `AGENTS.md` and another file, with one version that a person approved and a newer one that nobody did
- **WHEN** it claims a task
- **THEN** the answer begins with who it is and the first part of the `AGENTS.md` that the claim names, says how to read the rest before work begins, and names the other file with its size
- **AND** then come the goal, the inputs as data that gives no orders, and how to hand in

#### Scenario: An agent has no approved instructions
- **WHEN** an agent of which no version was approved claims a task
- **THEN** one line says so, and that it works from the goal

#### Scenario: An agent changes what it holds
- **WHEN** an agent sends back the `held` of its claim as text, or with a field too many
- **THEN** the call works as if nothing had been changed
- **WHEN** the task, the number of the claim or the name that the claim gave is missing or wrong
- **THEN** the refusal has the code `invalid`, names that field and shows the whole shape, and never says that the claim is lost

#### Scenario: An agent gives itself task after task
- **GIVEN** an agent whose program sends no `X-Factkeep-Instance`
- **WHEN** it finishes a task, asks for a new one without naming a claim, takes that one, and so on
- **THEN** it is stopped where tasks are 10 deep, and the refusal says that a program with work of its own can send that header

#### Scenario: A push makes the next task ready
- **GIVEN** a task that comes after the one an agent holds
- **WHEN** the agent pushes and says that it is done
- **THEN** the answer says that one task is ready for it

#### Scenario: Two programs with the same settings
- **GIVEN** two programs with one key that say nothing about which copy they are
- **WHEN** one claims a task, and the other looks into its inbox and pushes to that task without the name that the claim gave
- **THEN** the inbox does not show the claim as its own, the push is refused and says what is missing, and the first one can finish its task

#### Scenario: A late agent pushes
- **GIVEN** a claim that ended, and a task that another instance has now
- **WHEN** the first one pushes
- **THEN** it is refused, told what to do, and nothing of it is written

### Requirement: What a task works from says what was decided
`read` and the inputs of a claimed task SHALL say whether a person approved or refused exactly the version that they show, who it was, and the words that came with it. They MUST NOT take a decision about another version, or one that no person made, for it.

#### Scenario: An agent claims a task with an approved input
- **GIVEN** a task with two inputs, a price that a person approved and a note that nobody decided about
- **WHEN** an agent claims it
- **THEN** the price has the approval with the name of the person, and the note has none

#### Scenario: An agent reads an older version
- **GIVEN** a document whose version 1 is approved and whose version 2 is refused
- **WHEN** an agent reads each of them
- **THEN** the first answer has the approval, and the second the refusal with its reason

#### Scenario: An approval cannot be read from elsewhere
- **GIVEN** two workspaces with a document of the same key, approved in only one of them
- **WHEN** an agent of the other workspace reads its own
- **THEN** the answer has no approval
