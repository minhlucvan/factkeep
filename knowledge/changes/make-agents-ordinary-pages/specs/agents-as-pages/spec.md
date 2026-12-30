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
The side list SHALL show an agent below Members, with its pages and folders, while a person is at one of them. That is the same for an agent that a plugin runs. The pages MUST be ordinary pages.

#### Scenario: A person opens a page of an agent
- **WHEN** a person opens a page below `agents/keeper`
- **THEN** the side list shows it below the name of the agent, and the way at the top leads back to the agent

#### Scenario: An agent that a plugin runs
- **WHEN** a person opens the page of an agent that a plugin runs
- **THEN** it stands below Members like each other agent, and its settings and Members lead to the page of that plugin with its computers

#### Scenario: A person makes a page there
- **WHEN** a person makes a new page in the space of an agent
- **THEN** it lies below the agent, and opens in the editor like each page

### Requirement: Every agent has the same front page
The page of an agent SHALL have the same parts, however the agent runs: how it stands, the one thing to do next, and the tabs Overview, Inbox, Outbox, Tasks, Journal and Settings. A part of the overview with nothing in it MUST NOT be shown. A tab MUST NOT be shown if this space holds nothing for it.

#### Scenario: An agent that a runner starts
- **WHEN** a person opens the page of an agent that a plugin runs
- **THEN** all six tabs are there, and Overview is open

#### Scenario: An agent in a window
- **GIVEN** an agent that works in a window, to which nobody can write messages
- **WHEN** a person opens its page
- **THEN** it has the same page without Inbox, Outbox and the line to write to it

#### Scenario: The one thing to do next
- **WHEN** an agent was never started, was not heard for long, was let go, or is here
- **THEN** its page offers to start it, to bring it back, to take it back, or to give it work, and only one of these

#### Scenario: It asks something
- **GIVEN** a task of the agent that waits for the answer of a person
- **THEN** its overview shows the question first, with the way to answer it

### Requirement: The handbook is a page of the agent
The handbook of an agent SHALL be the first of its own pages, with each skill and what it learned as pages below it. The names of the files MUST NOT be needed to find them. What the agent learned MUST NOT wait for a yes, and a change of the handbook or a skill MUST wait for one. People SHALL write in the handbook and in a skill with the same editor as in each page.

#### Scenario: A person looks for a skill
- **WHEN** a person opens the handbook of an agent
- **THEN** they find each skill by its name, there and in the side list below the agent

#### Scenario: An address of before
- **WHEN** a person opens an address of the page as it was in 0.3.0, such as that of its rights or its space
- **THEN** they come to the part where that stands now

#### Scenario: A person changes the handbook
- **GIVEN** an agent whose handbook is approved
- **WHEN** a person writes in its handbook
- **THEN** a new version waits for a yes, the agent goes on with the approved one, and no other file of it changed

#### Scenario: Two people write in one skill
- **WHEN** two people change different parts of a skill at once
- **THEN** both changes stand there, and if both changed the same part, nothing is saved until the slower one chooses

#### Scenario: What an agent may do
- **WHEN** somebody tries to change the file with the rights of an agent in this way
- **THEN** it is refused, and nothing is written
