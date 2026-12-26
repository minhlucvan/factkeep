# Spec Delta

## ADDED Requirements

### Requirement: A scope says what it is for
A scope SHALL be able to have a title, a goal, a person as its owner, and an agent that manages it. Only an approved version SHALL count.

#### Scenario: An agent makes itself the lead
- **GIVEN** a scope that `agents/lead` manages
- **WHEN** `agents/writer` writes a version that names itself
- **THEN** it waits for a person, and `agents/lead` still manages the scope

### Requirement: The outcome is seen at the scope
The page of a scope SHALL show its goal, its artifacts with their state, the runs that contributed to each, and the runs that work there now. An agent SHALL read the same as text.

#### Scenario: A person looks at a customer
- **GIVEN** a scope with an approved artifact, one that waits, and one that is stale, from two runs
- **WHEN** a person opens the page of the scope
- **THEN** it shows the three states, which run each version came from, and what waits for this person

#### Scenario: A scope has no page of its own
- **WHEN** a person opens a scope without a goal
- **THEN** it shows its artifacts and runs, and how to give it a goal

### Requirement: The lead hears what needs a decision
When a run ends, an artifact is refused or becomes stale, or the goal changes, the agent that manages the scope SHALL get a task that says what happened, what each artifact lacks and which playbooks apply. There MUST be at most one such unfinished task for a scope.

#### Scenario: Three things happen
- **GIVEN** a scope with a lead and no such task
- **WHEN** a run ends, an artifact is refused and another becomes stale
- **THEN** there is one task for the lead, and its claim names all three

#### Scenario: The lead starts a run
- **GIVEN** a claimed task of the lead
- **WHEN** it starts a playbook in its scope, and then one in another scope
- **THEN** the first run is made, and the second is refused with the name of the scope

### Requirement: The lead cannot run on by itself
A scope MUST NOT get more than 20 tasks for its lead in a day, and none after five in a row that started no run and changed nothing. The page SHALL say why it stopped, and a person SHALL be able to start it again.

#### Scenario: The lead goes in circles
- **GIVEN** a lead whose last five tasks changed nothing
- **WHEN** another artifact becomes stale
- **THEN** there is no new task for the lead, and the page of the scope says why

#### Scenario: A busy day
- **GIVEN** a scope whose lead got 20 tasks today
- **WHEN** a run ends
- **THEN** there is no new task today, and the first one tomorrow names that run
