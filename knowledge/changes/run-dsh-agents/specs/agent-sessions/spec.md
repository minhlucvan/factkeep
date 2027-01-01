# Spec Delta

## Purpose

How an agent with a harness stays between pieces of work, does tasks by itself, and stops or comes back without losing or doubling anything.

## ADDED Requirements

### Requirement: An agent works by itself
An agent with a harness SHALL do a task from the claim to the result without asking for permission behind its wall. What it hands in MUST be a proposal under its own name, as with every agent.

#### Scenario: A task from the beginning to the end
- **GIVEN** an allowed agent, and a task for it that needs a file to be written and a command to be run
- **WHEN** the task becomes ready
- **THEN** it is claimed, done and handed in without a person, and the result is proposed by that agent

#### Scenario: An answer that is no page
- **GIVEN** a brief that asks which pages are needed, or a comment that asks the agent
- **WHEN** the agent begins
- **THEN** its first words name the one way to answer that, and with it the task ends

#### Scenario: The program asks for permission
- **WHEN** the harness asks the runner whether a tool may run
- **THEN** the answer is no, the agent goes on, and the log has the request

#### Scenario: The agent tries to approve
- **WHEN** the agent tries to approve its own result
- **THEN** it is refused, as for every agent

#### Scenario: It has its instructions and skills
- **GIVEN** an agent whose folder has an approved version with a skill, and a newer one that nobody approved
- **WHEN** it starts
- **THEN** the approved instructions and skill are in its folder, and the newer ones are not

### Requirement: Nothing runs without work
The harness SHALL start only for a task or a message, and SHALL end when neither came for ten minutes.

#### Scenario: A quiet day
- **GIVEN** an allowed agent without a task or a message
- **WHEN** a day passes
- **THEN** no harness was started and no token was used

#### Scenario: Work after a pause
- **GIVEN** an agent whose harness ended after a pause
- **WHEN** a message comes
- **THEN** the same session goes on, with the files and the talk from before

#### Scenario: A start request is not a run
- **GIVEN** an approved built-in agent with a ready task and a desktop app of this space
- **WHEN** a person presses Start and the server records the runner-start request
- **THEN** the server itself starts nothing: no task is claimed, no login is made for the agent, and it does not report that it works until the runner itself asks

### Requirement: A claim lasts as long as the work
The runner SHALL renew the claim while the agent works, up to the hours that the computer allows. A task whose agent stops without a result SHALL be given back with the reason.

#### Scenario: Long work
- **GIVEN** a task that takes longer than one claim
- **WHEN** another runner looks for work meanwhile
- **THEN** it does not get the task

#### Scenario: Too long
- **WHEN** an agent works longer than the hours allowed
- **THEN** it is stopped, and the task is given back and says so

#### Scenario: It ends without a result
- **WHEN** the agent says that it is done and has handed nothing in
- **THEN** the task is given back, and after five such sessions in a row the agent starts no more until a person looks

### Requirement: A failure doubles nothing
After the runner, the harness or the computer failed, no program of an agent MUST be left without a runner once a runner starts again, and no task MUST be lost or handed in twice.

#### Scenario: The runner is killed
- **GIVEN** an agent at work
- **WHEN** the runner is killed and starts again
- **THEN** what was left of the old one is gone, the session comes back, and the task gets one result

#### Scenario: The session cannot come back
- **WHEN** the harness says that it does not know the session any more
- **THEN** a new one begins in the same folder, and the page says that the agent forgot the talk before

#### Scenario: The server cannot be reached
- **GIVEN** a runner on another computer with an agent at work
- **WHEN** the network is gone until the claim ends
- **THEN** the agent is stopped at that time, and what it did stays in its folder

#### Scenario: The server is away when a session begins
- **GIVEN** an agent with a harness that begins no session without Factkeep
- **WHEN** the server cannot be reached
- **THEN** the runner starts no session, tries again later with longer pauses, and does not count it as a session without a result

### Requirement: A runner can be far away
The runner SHALL open every connection itself. A runner on the computer of the server and one elsewhere SHALL do the same.

#### Scenario: No open port
- **GIVEN** a runner on a computer that lets nothing in
- **WHEN** a task and then a message come
- **THEN** the agent does the task and answers

### Requirement: A person can stop it
"Stop" SHALL end the work of an agent with all that it started, and give its task back. "Turn off" SHALL also keep it from starting until someone at its computer turns it on. No page and no server MUST widen what a computer allows.

#### Scenario: Stop
- **GIVEN** an agent whose shell runs a long command
- **WHEN** a person presses Stop
- **THEN** within 30 seconds the command is gone and the task is given back, and nothing starts before a message or "Go on"

#### Scenario: Stop and a question to a tool
- **GIVEN** an agent that a person stopped or turned off
- **WHEN** a question to its tool waits
- **THEN** it does not start for that either, and the question stays open

#### Scenario: Stop and a task that it took by itself
- **GIVEN** an agent that took one more task than its runner gave it
- **WHEN** a person presses Stop
- **THEN** that task is given back too, with the reason, and no task that another start of the agent or a person holds

#### Scenario: Stop is not proven
- **GIVEN** a program behind the wall that cannot be ended
- **WHEN** a person presses Stop
- **THEN** the page does not say that it arrived, until nothing of the agent is left

#### Scenario: Nobody can be heard
- **WHEN** the runner hears nothing from the server for an hour, or its login ends
- **THEN** the work of the agent ends, also if it only answers a message

#### Scenario: The turn ended and a command goes on
- **GIVEN** an agent that started a program and ended its turn
- **WHEN** its task is handed in or given back, or the harness was idle for ten minutes
- **THEN** the program is ended with the harness, and the page showed until then that something still ran

#### Scenario: Stop reaches what a command left behind
- **GIVEN** an agent whose shell started a program that goes on by itself
- **WHEN** a person presses Stop
- **THEN** within 30 seconds that program is gone too, and the next message goes on in the same session

#### Scenario: The computer is not reached
- **GIVEN** a runner without a network
- **WHEN** a person presses Stop
- **THEN** the page says that it has not arrived, and until when the agent can go on at the most

#### Scenario: Turned off
- **GIVEN** an agent that a person turned off on the page
- **WHEN** someone writes to it, or presses "Go on"
- **THEN** it does not start, and the page says that only someone at its computer can turn it on

#### Scenario: The page asks for more
- **WHEN** a request to the server asks for a higher limit, another host or another program for an agent
- **THEN** it is refused, and the runner goes on with the settings of its computer
