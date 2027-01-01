# Spec Delta

## ADDED Requirements

### Requirement: An agent that is out reads nothing
The server SHALL refuse every request of an agent that a person took out of the team, from its next question on, over every way in and with every login of that agent. Only the question who it is MUST still be answered. The refusal MUST tell nothing of the space.

#### Scenario: It reads after it was taken out
- **GIVEN** an agent with a login that a person took out of the team
- **WHEN** it reads a page, a file, a history or the journal, searches, or lists what changed, over HTTP, MCP or the command line
- **THEN** each is refused with the reason, and no answer has a word, a key or a number of the space

#### Scenario: A request was open already
- **GIVEN** an agent that waits for work, and one that listens to the news
- **WHEN** a person takes it out
- **THEN** both end within two seconds, and tell nothing of what is written afterwards

#### Scenario: It has a second login
- **GIVEN** an agent with logins on two computers
- **WHEN** a person takes it out
- **THEN** both are refused, and other agents on those computers work on

#### Scenario: It comes back
- **WHEN** a person takes it into the team again
- **THEN** it reads and works with the same login

### Requirement: An agent has skills
The folder of an agent SHALL be able to name pages as its skills. At its start the agent SHALL get the approved version of each, and MUST NOT get one that no person approved.

#### Scenario: An agent starts with its skills
- **GIVEN** an approved agent with two skills that are approved
- **WHEN** it starts
- **THEN** its order names each skill with what it is for, and how to read exactly the approved version

#### Scenario: A newer version of a skill waits
- **WHEN** an agent starts while a newer version of its skill waits for a yes
- **THEN** it gets the last approved one, and a line says that a newer one waits

#### Scenario: Nobody approved the skill
- **WHEN** a skill was never approved, lost its yes, or is in the trash
- **THEN** it does not come, and a line says which one and why

#### Scenario: The skill moved
- **WHEN** a skill has another address since the yes to the agent
- **THEN** the agent gets it from there

#### Scenario: A skill that the agent may not see
This comes with the wall for reading, and not before.
- **GIVEN** a skill in a place that the agent may not read
- **WHEN** a person gives it to the agent, and the agent starts
- **THEN** the person is told, and the agent does not hear of that skill

#### Scenario: Something that cannot be a skill
- **WHEN** a folder names the handbook of an agent, that of the space, a place of Factkeep, or more than 20 skills
- **THEN** it is refused with the reason

#### Scenario: Who uses a skill
- **GIVEN** a skill in the approved folder of one agent, in a folder of a second one that waits, and in that of a third one that is out
- **WHEN** a person opens the skill
- **THEN** it says that the first one uses it, and names no other

#### Scenario: Nobody uses a skill yet
- **GIVEN** a page below `skills` that no agent has, and a page elsewhere that no agent has
- **WHEN** a program reads both
- **THEN** the first one says with an empty list that no agent uses it, and the second one says nothing about it

### Requirement: A person changes what an agent has
A person SHALL be able to change the skills, the tools and the place of an agent on its page. The change MUST NOT count before a person who may approve said yes, and an agent MUST NOT be able to do it for itself.

#### Scenario: A person gives a skill
- **GIVEN** an approved agent, and the person who looks after it, who may also approve and has its page open
- **WHEN** they add a skill and say yes
- **THEN** a new approved version has it, and every other file of the folder is the same

#### Scenario: Someone who does not look after the agent
- **WHEN** a person changes an agent that someone else looks after, and may not manage the space
- **THEN** it is refused, also if they may approve, and the message names who looks after it

#### Scenario: Whoever looks after it may not approve
- **WHEN** the person who looks after the agent may not approve, and sets a tool to "no"
- **THEN** the change waits, the approved version goes on to count, and the page says so

#### Scenario: Something else waits in the folder
- **GIVEN** a newer version of the handbook that waits
- **WHEN** a person changes a tool and says yes in the same step
- **THEN** nothing is approved, and they are asked to read all that waits first

#### Scenario: Someone was faster
- **WHEN** the folder changed since the person read it
- **THEN** nothing is written, and they are told

#### Scenario: An agent wants more
- **WHEN** an agent uses this action, for itself or for another one
- **THEN** it is refused, and nothing is stored

### Requirement: An agent can be given to another person
The person who looks after an agent, and whoever may manage the space, SHALL be able to give it to another person of the space. The history MUST tell who gave it to whom and when, and an agent MUST NOT be able to give away itself or another one.

#### Scenario: Ana gives the agent to Ben
- **GIVEN** an agent that Ana looks after
- **WHEN** Ana gives it to Ben
- **THEN** Ben looks after it on its page and in the list, Ben and not Ana can change it, and the history says who did it and when

#### Scenario: What ends is said before
- **GIVEN** an agent with logins on two computers and a task that it holds
- **WHEN** Ana is about to give it to Ben
- **THEN** she reads how many logins end and on which computers, which work goes back, and that Ben can read the desk of the agent

#### Scenario: The logins of before
- **WHEN** Ana gave the agent to Ben
- **THEN** each login of the agent through Ana is refused from its next question on, its task is free for others, and Ben can start it on their computer under the same name

#### Scenario: Ana logs it in again at the same moment
- **WHEN** a computer of Ana gets a new login for the agent while she gives it to Ben
- **THEN** that login does not work

#### Scenario: Ana gets it back
- **WHEN** Ben gives the agent to Ana again
- **THEN** her old logins stay ended, and a new one works

#### Scenario: The server stops in between
- **WHEN** the server stops right after the agent was given to Ben, and starts again
- **THEN** no login through Ana works

#### Scenario: What it tries goes along
- **GIVEN** a suggestion of this agent that waits for Ana
- **WHEN** Ana gives the agent to Ben, who may approve
- **THEN** it waits for Ben

#### Scenario: Someone else gives it away
- **WHEN** a person who neither looks after the agent nor may manage the space, or any agent, gives it to someone
- **THEN** it is refused, and nothing is stored

#### Scenario: To someone who cannot look after it
- **WHEN** the new one is an agent, is not in the space, or may only read
- **THEN** it is refused with the reason

#### Scenario: How it stands changes later
- **WHEN** a person puts the agent on trial after it was given away
- **THEN** Ben goes on to look after it

### Requirement: Each tool says who stops it
The page SHALL say for each tool whether the server stops it, a hook in the window does, or the agent is only told. The server MUST refuse a tool of a plugin bundle that the approved folder of the asking agent sets to "no".

#### Scenario: A person reads the tools
- **GIVEN** an agent with a bundle tool set to "no", its e-mail set to "asks first", and a website that it uses alone
- **WHEN** a person opens its page
- **THEN** the first says that Factkeep stops it, the second that Claude Code asks if the plugin runs there, and the third that the agent is told

#### Scenario: A bundle tool is set to no
- **WHEN** the agent asks that tool, over HTTP, MCP or the command line
- **THEN** it is refused with the reason, and no task is made

#### Scenario: The no is written in another way
- **WHEN** the folder names the tool by its key, by its bundle, only by its last name, in other capitals, or by an address that it had before
- **THEN** it is refused each time

#### Scenario: A tool that runs first is set to no
- **WHEN** the agent asks a tool that needs one that it may not use
- **THEN** all of it is refused, and the message names the one that is set to "no"

#### Scenario: The no comes at the same moment
- **WHEN** a person approves the "no" while the agent asks the tool
- **THEN** either the question came first, or it is refused

#### Scenario: A bundle tool asks first
- **WHEN** the agent asks a bundle tool that is set to "asks first"
- **THEN** it runs, and the page says that the agent is only told to ask

### Requirement: The hook asks if it cannot know
In a window that became an agent, the hook SHALL ask a person before a tool is used if it cannot read what the agent may do. It MUST refuse a tool that the window still remembers as "no", and MUST NOT say that a tool is allowed. In a window that is no agent it MUST stay silent.

#### Scenario: The settings are damaged
- **GIVEN** a window that is an agent, and a tool that is set to "no"
- **WHEN** the settings on that computer have a mistake, cannot be read, are gone, or miss this agent, and the tool is used
- **THEN** the tool is refused if the window still remembers its "no", and the person is asked if it does not
- **AND** the person is asked about every other tool, and told how to start the agent again

#### Scenario: The person works in another window
- **GIVEN** the same damaged settings
- **WHEN** the person uses a tool in a window that is no agent
- **THEN** no hook says, asks or refuses anything

#### Scenario: The folder of the agent cannot be read
- **WHEN** an agent starts and what its folder says about tools cannot be read
- **THEN** it does not start, and the reason is said

#### Scenario: A new no reaches an open window
- **GIVEN** a window that is an agent
- **WHEN** a person approves a tool as "no", and the agent uses any `factkeep` command afterwards
- **THEN** the hook refuses that tool from then on, without a new start

### Requirement: A read says how an agent begins
The setup read of an agent SHALL say whether it is or will be Built-in, whether a desktop app of this server is there to start a built-in agent, and how its last fixed request stands. Admin MUST read as Built-in before its first yes and after it; a window agent MUST read as not Built-in. The read MUST keep the fields that it had.

#### Scenario: Admin before its yes
- **GIVEN** a space with admin that nobody said yes to yet
- **WHEN** a person reads the setup of admin
- **THEN** it says that admin is Built-in and does not work by itself yet, its version and its approved version are 1 (the seed folder that came with the space), and its handbook is the one that the first yes covers; after the click that says yes, a new version is approved, it reads Built-in and working by itself, and the round of each morning is approved

#### Scenario: A window agent
- **GIVEN** an admin that a person put into a window, or a new agent whose folder says `window = true` and names no harness
- **WHEN** a person reads its setup
- **THEN** it says that it is not Built-in

#### Scenario: A desktop app is there
- **WHEN** the desktop app of this space asks for work, and when no desktop app asks for ten seconds
- **THEN** the setup read says that a desktop app is there, then that it is not; a desktop app of another space does not count for this one

#### Scenario: The last start
- **WHEN** a request for this agent waits, is taken by the desktop app, fails with a plain sentence, or is reported done
- **THEN** the setup read says queued, preparing, failed with that sentence, or none
