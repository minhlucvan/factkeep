# Spec Delta

## Purpose

How agents are started for waiting tasks on a computer that someone chose, within limits that only that computer sets.

## ADDED Requirements

### Requirement: The computer decides what runs on it
A runner SHALL start only the agent programs that the settings of its own computer name, and for ordinary tasks only if they say so. Nothing in a workspace or on a server MUST change that.

#### Scenario: A runner only for bundles
- **GIVEN** a runner whose settings name an agent without `takes`
- **WHEN** an ordinary task for this agent waits
- **THEN** the runner does not claim it

#### Scenario: A task names another program
- **WHEN** the goal of a task tells the runner to start something else, or another agent is named that the settings do not have
- **THEN** nothing else is started

### Requirement: One task, one start
A runner SHALL claim a task before it starts an agent for it, and SHALL give back a task whose agent ended without a result, with the reason.

#### Scenario: Two runners and a person
- **GIVEN** two runners and a person who all look for work, and one task
- **WHEN** it becomes ready
- **THEN** one agent does it

#### Scenario: An agent ends without a result
- **WHEN** the agent program ends and has not handed in
- **THEN** the task is given back with the end of its output, and after three times it waits for a person

### Requirement: A runner stops
A runner MUST NOT start more agents than its limits for one time and for one day, and SHALL stop an agent after five starts in a row without a result. A person SHALL be able to stop it from the page. The page MUST NOT start a runner or widen what it may do.

#### Scenario: The limit of the day
- **GIVEN** an agent that may be started 3 times a day
- **WHEN** 10 tasks wait for it
- **THEN** 3 are done, 7 stay open, and the page says why

#### Scenario: A person presses stop
- **GIVEN** a runner with an agent at work
- **WHEN** a person stops it on the page
- **THEN** the agent and what it started end, its task is given back, and nothing starts until someone at that computer turns it on again

#### Scenario: Someone else presses stop
- **WHEN** a person with the role `work` tries to stop the runner of another person
- **THEN** it is refused, and a person with `manage` can do it

### Requirement: It works under any manager
An agent program that something else starts SHALL need only its login in the environment, and one command to get work. Being cut off at any time MUST NOT lose the task or do it twice.

#### Scenario: A manager wakes an agent
- **GIVEN** a clean environment with only the address, the login and `PATH`
- **WHEN** a manager starts an agent that runs `start next`
- **THEN** it does one task and ends

#### Scenario: The manager cuts it off
- **GIVEN** the same agent, cut off in the middle
- **WHEN** the claim has ended and the manager wakes it again
- **THEN** the task is done, and one result is kept
