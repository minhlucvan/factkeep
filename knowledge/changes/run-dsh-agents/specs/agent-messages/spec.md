# Spec Delta

## Purpose

How a person and an agent write to each other on the page of the agent, and what people can see of its work while it goes on.

## ADDED Requirements

### Requirement: A person writes to an agent on its page
A person with the role `work` or more SHALL be able to write to an agent with a harness, and its answer SHALL stand below the message. An agent MUST NOT write a message to another agent.

#### Scenario: A question and its answer
- **GIVEN** an agent without work
- **WHEN** a person asks it which files it has
- **THEN** it wakes, and its answer stands on the page for everyone who can read the space

#### Scenario: Someone who only reads
- **WHEN** a person with the role `read` writes a message
- **THEN** it is refused, and nothing starts

#### Scenario: An agent writes to an agent
- **WHEN** an agent sends a message to another agent
- **THEN** it is refused, and the answer says to ask for a task

#### Scenario: Another space
- **WHEN** a person of one space writes to an agent of another, or looks for its messages
- **THEN** it is refused as if that agent did not exist

### Requirement: A message is given at most once
The runner SHALL mark a message as given before it gives it to the agent. If it is not known whether the agent read it, the page SHALL say so, and the message MUST NOT be sent again by itself.

#### Scenario: The runner dies in between
- **GIVEN** a message that was marked and whose answer has not come
- **WHEN** the runner is killed and starts again
- **THEN** the agent does not get it a second time, and the page offers to send it again

#### Scenario: No runner is there
- **GIVEN** an agent whose runner is off
- **WHEN** a person writes to it
- **THEN** the message waits, and the page says when that runner was last seen

### Requirement: A message can wait or interrupt
A message during work SHALL wait until the agent ends its turn. "Stop and say this" SHALL end the turn and give the message at once. Either way the task MUST stay with the agent.

#### Scenario: A message during work
- **GIVEN** an agent in the middle of a task
- **WHEN** a person writes to it
- **THEN** the page says that the message waits, the turn goes on, and the answer comes after it

#### Scenario: Stop and say this
- **GIVEN** the same agent
- **WHEN** a person chooses "Stop and say this"
- **THEN** the turn ends, the agent gets the message, and it still holds its task

#### Scenario: Two people write
- **WHEN** two people write to the same agent at the same moment
- **THEN** it gets both messages, one after the other, each with the name of who wrote it

### Requirement: An agent hears of a no once
When an agent with a harness starts for a task or a message, its first words SHALL name what a person refused of its work outside of a task since it was last told, with the words of that person as a quote. A no MUST NOT start the agent, let it go on after a Stop, or stand among its messages.

#### Scenario: A person says no while it is stopped
- **GIVEN** a stopped agent, and a page that it wrote
- **WHEN** a person refuses that page with a reason, and later lets the agent go on
- **THEN** the agent does not start for that, reads the no with the reason when it starts for a message, and does not read it again at the start after that

#### Scenario: A question to a tool comes in between
- **GIVEN** a no that the agent has not been told
- **WHEN** it starts for a question to a tool, and later for a message
- **THEN** the no stands in the words of the message, and not in those of the question

#### Scenario: A no without a reason
- **WHEN** a person refuses a page and gives no reason
- **THEN** the agent reads only which page it was, and that it was refused

### Requirement: People see the work, and the store does not keep it
The page SHALL show which tool the agent uses now and how the last ones ended, at most five seconds late. The live work MUST NOT be written to the store. The full log SHALL stay on the computer of the runner and be deleted after 14 days.

#### Scenario: Someone watches
- **GIVEN** an agent that runs a command
- **WHEN** a person has its page open
- **THEN** the command stands there while it runs, and then how it ended

#### Scenario: Someone looks for the work in the store
- **GIVEN** an agent whose command printed "blue teapot"
- **WHEN** someone reads every version in the store
- **THEN** those words are nowhere, unless the agent wrote them in a message or a result

#### Scenario: The server starts again
- **WHEN** the server starts again during work
- **THEN** the messages are there, and the live work goes on from that moment

#### Scenario: Someone who cannot read the space
- **WHEN** a person without access asks for the live work of an agent
- **THEN** it is refused, as for its page
