# Spec Delta

## Purpose

Where a person finds agents and plugins, how one comes into a space, and what the page of an agent shows of what plugins ask it.

## ADDED Requirements

### Requirement: One place for what can be added
The app SHALL have one page with all agents and plugins that come with the program. Before a person adds one, it MUST say what it does, what it reads, whether it may write, where it runs and where the pages go.

#### Scenario: A person looks for an agent
- **WHEN** a person opens the marketplace
- **THEN** each agent and plugin that comes with the program stands there, with whether this space has it

#### Scenario: Before it is added
- **WHEN** a person opens one of them
- **THEN** they read what it reads, whether it may write, where it runs and that the pages go to DeepSeek, before the button to add it

#### Scenario: A person who only reads
- **WHEN** somebody without the right to write opens one of them
- **THEN** there is no button to add it, and it says who can

### Requirement: Adding gives no right
Adding an agent or a plugin SHALL only bring its files in. Nothing of it MUST run before a person approved it.

#### Scenario: A plugin is added
- **WHEN** a person adds a plugin that comes with the program
- **THEN** its files wait for a yes, and it answers nothing before

#### Scenario: A plugin that is there already
- **WHEN** a person adds a plugin whose key exists in the space
- **THEN** it is refused, and what is there stays as it is

#### Scenario: A folder of one's own
- **GIVEN** a folder with `plugin.toml` or `AGENTS.md`
- **WHEN** a person chooses it
- **THEN** it comes in under the name of the folder, without its hidden files, and waits for a yes

#### Scenario: A folder that is neither
- **WHEN** the folder has none of these files, or too many files
- **THEN** nothing is sent, and the page says what is missing

### Requirement: The page of an agent shows what plugins ask it
The page of an agent SHALL show the last answer to each question that an approved plugin asks it, and when that plugin asks by itself.

#### Scenario: What admin found
- **GIVEN** an admin that finished a round
- **WHEN** a person opens its overview
- **THEN** what it found stands there, with a link to the page and a button to ask again now

#### Scenario: A round is on its way
- **GIVEN** a question that is not answered yet
- **WHEN** a person opens the overview
- **THEN** it says so, and there is no second question to send

#### Scenario: When admin starts
- **WHEN** a person opens "When it starts" of admin
- **THEN** the round of each morning stands there with its time, and why it stopped if it did

### Requirement: A preset is one add away
The presets researcher, writer and builder SHALL each be addable in one step and land on the agent's page ready for its one click: its folder SHALL name the built-in DeepSeek Harness, it MUST wait for a yes, and its setup read MUST say Built-in and that it works by itself. Admin is already in every space and MUST NOT be added a second time: taking its template again MUST be refused and MUST write nothing.

#### Scenario: A preset comes built-in
- **WHEN** a person adds researcher, writer or builder
- **THEN** it is there under its name with a folder that says `runs = "plugins/dsh"`, nothing is approved yet, and its setup read says Built-in and working by itself

#### Scenario: Admin is not added again
- **GIVEN** a space with its admin
- **WHEN** a person takes the admin template again
- **THEN** it is refused with `exists`, and the folder of admin stays as it is
