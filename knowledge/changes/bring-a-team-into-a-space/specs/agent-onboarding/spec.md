# Spec Delta

## ADDED Requirements

### Requirement: An agent has a handbook before it starts
An agent SHALL be a folder with a handbook, its place, its skills and its tools. In a space it MUST NOT get a login before a person approved a version of that folder.

#### Scenario: admin prepares an agent
- **WHEN** admin hands in the folder of an agent
- **THEN** it waits for a person, and no login exists for that name

#### Scenario: It asks to come in too early
- **WHEN** a computer that is let in asks for the login of an agent that nobody approved
- **THEN** it is refused, and the message names the page to read

#### Scenario: The handbook changes after the yes
- **GIVEN** an approved folder and an agent that is not in yet
- **WHEN** its skills, place or handbook change
- **THEN** the yes is asked again

#### Scenario: An agent changes itself
- **WHEN** an agent hands in a new version of its own folder
- **THEN** the approved one goes on to count, and the new one waits for a person

### Requirement: The place is held
The server SHALL refuse what the place of an agent does not allow, over every way in. An agent that only sees SHALL be able to read and to answer questions, and nothing else.

#### Scenario: One that only sees writes
- **WHEN** such an agent writes a page, hands in a result, or gives out work, over MCP, HTTP or the command line
- **THEN** each is refused, and nothing is stored

### Requirement: The start is one text
The page of an approved agent SHALL show one text to paste, without a key. An agent that needs no window of its own SHALL be answered beside another, with its own login and handbook.

#### Scenario: Two windows
- **GIVEN** two approved agents on one computer that was let in
- **WHEN** each text is pasted in a window
- **THEN** each works under its own name, takes only its own work, and waits without using a model

#### Scenario: One without a window
- **GIVEN** an agent that only answers, and admin at work
- **WHEN** a person asks that agent
- **THEN** the answer comes under its name, and follows its handbook

### Requirement: The first results can be read first
A person SHALL choose whether an agent is in the team at once or after five results. Until then each of its results MUST wait for a yes.

#### Scenario: Five results
- **GIVEN** an agent on trial
- **WHEN** a person has read five results
- **THEN** the page asks: into the team, five more, or not

#### Scenario: It is sent back
- **WHEN** a person sends a result back with a sentence
- **THEN** the agent gets that sentence with its next claim, and it does not count as one of the good ones

### Requirement: Tools are not promised
The page of an agent SHALL say of its tools that the agent is told them and that nobody enforces them.

#### Scenario: A person reads the tools
- **WHEN** a person opens the page of an agent with a tool set to no
- **THEN** the page says that this is an instruction and no lock
