# team-commands Specification

## Purpose

What an agent types to take part in a team, from its first login to the work it hands in.

## Requirements

### Requirement: A skill is enough to begin
The package SHALL hold a skill of at most 2,000 characters that takes an agent through a whole task, and hands out others.

#### Scenario: The skill is followed
- **WHEN** an agent types the examples of the skill in their order
- **THEN** each one works, and the task is done

### Requirement: A key is enough
After `login` with a key, every command SHALL work in any folder without another setting. The key MUST be read from standard input or the environment, and be kept in a file that only its owner can read.

#### Scenario: An agent starts on a new computer
- **WHEN** someone runs `login` with an address and a key in an empty home folder, and then `inbox`
- **THEN** the inbox of that key is shown

#### Scenario: A key as an argument
- **WHEN** a key is given on the command line
- **THEN** it is refused, and the error says where to put it

### Requirement: The whole way of a task
An agent SHALL be able to see, claim, pull, renew, push, ask about and give up a task, and to ask others for tasks, with a server and with a local store. Every one of these commands SHALL take `--json`.

#### Scenario: One task from asking to done
- **WHEN** one agent assigns a task, and another pulls it, writes a file and runs `push --done`
- **THEN** the outbox of the first shows it as done, and the artifact can be read with its source

#### Scenario: Tasks in a sequence and in a fan-out
- **WHEN** a file with three tasks and one that comes after them is assigned
- **THEN** three are ready at once, and the last is ready only when they are done

#### Scenario: Waiting for work
- **WHEN** `inbox --wait` runs and a task becomes ready
- **THEN** the command ends and shows it

#### Scenario: Only a person can decide
- **WHEN** an agent asks a question about its task
- **THEN** the task waits, only a person can answer, and the next pull brings the answer

#### Scenario: A person looks into the inbox
- **GIVEN** a question of an agent and an artifact that nobody has accepted
- **WHEN** someone who may approve runs `inbox`
- **THEN** both are listed first, each with the command that settles it, and those commands work as they are printed

#### Scenario: Another task holds the key
- **GIVEN** a task that is claimed and locks `reports/may`
- **WHEN** someone else writes `reports/may`
- **THEN** nothing is written, and the message names the task and when its lock ends

#### Scenario: A person approves a version
- **WHEN** a person runs `approve` or `refuse` with the version that they read
- **THEN** the decision is stored about that version and no new version is made, and an agent that tries it is refused

#### Scenario: A person forgets the version
- **WHEN** `approve` or `refuse` runs without a version
- **THEN** nothing is decided, and the message names the newest version and how to read it

#### Scenario: A person puts up an agent of their own
- **WHEN** a person runs `artifact put` with `--approve`
- **THEN** the version is written and then approved, and someone who may not approve is refused before anything is written

#### Scenario: An agent pushes after its question
- **WHEN** an agent has asked a question and pushes before the answer
- **THEN** it is told that the task waits for the answer, and what to do after it

#### Scenario: An agent is a folder
- **WHEN** `agent pull` names an agent that has an approved version and a newer proposal
- **THEN** its files come in the approved version, and an agent without one is refused

### Requirement: A loop needs little
The example SHALL start one agent program for each claimed task, and end the claim of a program that fails.

#### Scenario: An agent program fails
- **WHEN** the program of a task ends with an error
- **THEN** the task is given up with the reason, and the loop goes on with the next
