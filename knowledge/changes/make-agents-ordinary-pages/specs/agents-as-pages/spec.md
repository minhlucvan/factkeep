# Agents as pages

## ADDED Requirements

### Requirement: An agent has a look, and its yes stays
A person SHALL choose the icon, the colour and the cover of an agent as of each page. Such a choice MUST NOT make a new version of its handbook.

#### Scenario: A person gives an agent an icon
- **GIVEN** an agent whose handbook is approved
- **WHEN** a person chooses an icon and a cover for it
- **THEN** the list of agents says them, and the approved version is the same as before

#### Scenario: Two people choose at once
- **WHEN** somebody chooses a look and did not see that another person chose one meanwhile
- **THEN** it is refused, and the answer says how the agent looks now

#### Scenario: An agent wants another look
- **WHEN** an agent, or the login of a computer, sends a look for an agent
- **THEN** it is refused, and says that a person does this

### Requirement: One sees which program an agent runs with
The app SHALL show a mark for the program of an agent, with its name where there is room. If nobody said which it is, the app MUST NOT guess.

#### Scenario: An agent with an icon of its own
- **WHEN** a person chose an icon for an agent that DeepSeek Harness runs
- **THEN** the icon is shown, with the mark of the program small in its corner

#### Scenario: Nobody said the program
- **WHEN** an agent works in a window, and nobody said with which program
- **THEN** it has the sign of an agent and no mark

#### Scenario: A person said the program
- **GIVEN** a person who chose Claude Code for a new agent
- **WHEN** somebody looks at the list of agents
- **THEN** it has the mark of Claude Code, until a plugin runs it

### Requirement: A new agent begins as an empty page
Whoever may write SHALL get a page for a new agent with a name, a choice of the program, and a place for what it takes care of. The page MUST NOT offer what does not exist here.

#### Scenario: A person writes what it should do
- **WHEN** a person writes a name and what the agent takes care of, and brings it in
- **THEN** its handbook has these words, and it starts only after a yes

#### Scenario: Only one place to run
- **WHEN** agents can run only on the computer of the person
- **THEN** the page has no choice for that

#### Scenario: A ready one
- **WHEN** a person chooses the researcher on that page
- **THEN** they come to its page in the marketplace

### Requirement: The space of an agent is seen where one is inside
The side list SHALL show the pages and folders below an agent while a person is at one of them. They MUST be ordinary pages.

#### Scenario: A person opens a page of an agent
- **WHEN** a person opens a page below `agents/keeper`
- **THEN** the side list shows it below the name of the agent, and the way at the top leads back to the agent

#### Scenario: A person makes a page there
- **WHEN** a person makes a new page in the space of an agent
- **THEN** it lies below the agent, and opens in the editor like each page
