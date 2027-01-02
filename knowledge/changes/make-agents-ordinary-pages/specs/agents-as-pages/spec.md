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
The app SHALL show a mark for the program of an agent, with its name where there is room. The page of an agent SHALL say With for every agent: Built-in for admin and for each agent that a plugin runs, Claude Code, Claude Cowork or Codex for the program that a person chose, and Another when nobody said which. If nobody said which it is, the app MUST NOT guess.

#### Scenario: An agent with an icon of its own
- **WHEN** a person chose an icon for an agent that DeepSeek Harness runs
- **THEN** the icon is shown, with the mark of the program small in its corner

#### Scenario: Nobody said the program
- **WHEN** an agent works in a window, and nobody said with which program
- **THEN** it has the sign of an agent, no mark, and its page says With Another

#### Scenario: A person said the program
- **GIVEN** a person who chose Claude Code, Claude Cowork or Codex for a new agent
- **WHEN** somebody looks at the list of agents and at its page
- **THEN** it has the mark of that program, until a plugin runs it, and its page says With with that name

#### Scenario: With is on every agent
- **WHEN** a person opens the page of admin, of a preset, or of an agent that works in a window
- **THEN** the page says With for each of them: Built-in for admin and each agent that a plugin runs, the program for a window agent, and Another when nobody said which

### Requirement: A small form adds an agent
Whoever may write SHALL get a small form to add an agent: a name, what it should take care of, and With. The form MUST NOT offer a Profile, MUST NOT offer admin again, and MUST NOT offer what does not exist here. The presets researcher, writer and builder SHALL be one-click adds that land on the agent's page, ready for its one click.

#### Scenario: A person writes what it should do
- **WHEN** a person writes a name and what the agent takes care of, chooses With and adds it
- **THEN** its handbook has these words, with the program of that With, and it lands on its page where it starts only after a yes

#### Scenario: Only one place to run
- **WHEN** a person opens the add-agent form
- **THEN** With names only Built-in, Claude Code, Claude Cowork, Codex and Another, and there is no choice of a computer or of a cloud

#### Scenario: A ready one
- **WHEN** a person presses Add researcher in the add-agent form
- **THEN** researcher is added with its handbook as a Built-in agent, and they land on its page, ready for its Start

#### Scenario: The presets add in one click
- **WHEN** a person opens the add-agent form and presses Add writer
- **THEN** writer is added as a Built-in agent with its handbook, and the page of writer opens

#### Scenario: Admin is not offered in the form
- **WHEN** a person opens the add-agent form in a space that has admin
- **THEN** the form says that admin is already here, and there is no preset or field to add admin again

#### Scenario: No Profile in the form
- **WHEN** a person opens the add-agent form
- **THEN** there is no Profile field and no choice of a model; its access is chosen on the agent's own Settings after it comes in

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
The page of an agent SHALL have the same parts, however the agent runs: icon and name, one state line, With, Model, one primary action, and the tabs Overview, Inbox, Outbox, Tasks, Journal and Settings. A part of the overview with nothing in it MUST NOT be shown. Inbox, Outbox and the line to write to it MUST NOT be shown for an agent that nobody can write to. Admin SHALL have the same page as every agent.

#### Scenario: An agent that a runner starts
- **WHEN** a person opens the page of an agent that a plugin runs
- **THEN** all six tabs are there, and Overview is open

#### Scenario: An agent in a window
- **WHEN** a person opens the page of an agent that works in a window
- **THEN** it has the same six tabs, and the buttons to stop it are not there

#### Scenario: An agent without a window of its own
- **GIVEN** an agent that admin starts beside itself, so that nobody reads messages to it
- **WHEN** a person opens its page
- **THEN** it has the same page without Inbox, Outbox and the line to write to it

#### Scenario: The one thing to do next
- **WHEN** an agent was never approved, was let go, lost its window, or is here
- **THEN** its page offers Start <name> or Open Claude Code with the yes, Take it back, Bring it back, or Give work, and only one of these is the main action

#### Scenario: It asks something
- **GIVEN** a task of the agent that waits for the answer of a person
- **THEN** its overview shows the question first, with the way to answer it

#### Scenario: Admin has the same page
- **GIVEN** admin, which a plugin runs
- **WHEN** a person opens its page
- **THEN** its face, name, state, With Built-in, Model, primary action, tabs and handbook stand in the same frames as any agent's, and its description and round stand on the Overview

#### Scenario: A reader sees the facts and no button
- **WHEN** a person who may only read opens the page of a new agent
- **THEN** its handbook and its state are there, and there is no button to start it

#### Scenario: Only who may approve sees the start
- **WHEN** a person who may write but not approve opens the page of a new agent
- **THEN** there is no Start or Open button; a person who may approve or manage sees it

### Requirement: The handbook stands on the page, and the click is the yes
The handbook of an agent SHALL stand on its page while it has no yes or while a newer one waits. The one primary button SHALL be the person's yes to the handbook, the program that runs it and, for admin, its round. A press MUST NOT start an agent before it is approved, and the version that the person read SHALL go with the yes. A changed handbook SHALL ask for a new yes with the same button.

#### Scenario: The handbook is on the page before the yes
- **WHEN** a person opens the page of an agent whose handbook has no yes
- **THEN** the whole handbook stands on the page, and the one button above it says Start <name> — you agree to this handbook

#### Scenario: The press that starts it is the yes
- **GIVEN** a new built-in agent whose handbook or whose kit waits for a yes, admin in a fresh space included (its first pages have a yes, but not its kit)
- **WHEN** an approver presses Start <name>
- **THEN** that press says yes to its handbook and its program with the version that was read, and the agent starts in the same click

#### Scenario: A changed handbook asks again
- **GIVEN** an agent whose handbook has a yes and a newer version that waits
- **WHEN** a person opens its page
- **THEN** the primary button is Start <name> again, and that press is the new yes

### Requirement: One click starts a built-in agent
For a built-in agent, a press of the primary button SHALL be the yes and the start in one, with no question of a computer, a command, a code, a download or a daily limit. A DeepSeek key SHALL be asked for once, only when Vault has none, and SHALL never be shown again. The page SHALL say Starting…, Works by itself, Needs a DeepSeek key or Start again, and offer Claude where no desktop app can start a built-in agent.

#### Scenario: The key is asked once
- **GIVEN** a new built-in agent and no DeepSeek key in Vault
- **WHEN** an approver presses Start <name>
- **THEN** one small dialog asks for a DeepSeek key only, with where to get one and Save and start, and the key is kept sealed in Vault and never shown again; pressing Not now leaves the agent as it was, with a plain Needs a DeepSeek key line and Start

#### Scenario: One click with the key saved
- **GIVEN** a built-in agent whose model has a DeepSeek key saved in Vault
- **WHEN** an approver presses Start <name>
- **THEN** no dialog stands between the press and the start: the page says Starting… and then Works by itself when the runner is heard

#### Scenario: Starting and then works by itself
- **WHEN** the yes is given and the desktop app is preparing the runner
- **THEN** the page says Starting…, and when the runner is heard it says Works by itself; a failure shows its plain sentence with Start again

#### Scenario: A built-in agent that cannot run here
- **GIVEN** a built-in agent on a server with no desktop app
- **WHEN** a person opens its page
- **THEN** it says plainly that a built-in agent works by itself in the Factkeep app on a Mac, and offers Open Claude Code

#### Scenario: A built-in agent on a Mac with no key saved
- **WHEN** a person who may approve opens the page of a new built-in agent and Vault has no DeepSeek key for its model
- **THEN** its state says Needs a DeepSeek key, and Start opens the one key dialog

### Requirement: A Claude agent opens its program with one click
For an agent that works in a window, the primary button SHALL be Open Claude Code, Open Cowork or Open Codex. For an agent whose handbook has no yes, the same press SHALL first be the yes and then ask the server for the prompt. The prompt SHALL join the space and take the waiting work, with no key and no Factkeep secret. In a browser a dialog SHALL show it with Copy prompt; the page SHALL say that the program works while its window is open and what it reads goes to its maker.

#### Scenario: Open Claude Code or Cowork
- **GIVEN** a window agent whose handbook has a yes and whose program is Claude Code or Claude Cowork
- **WHEN** a person who may approve opens its page
- **THEN** the primary button says Open Claude Code or Open Cowork, and pressing it asks the server for the prompt

#### Scenario: Open with the yes first
- **GIVEN** a new window agent whose handbook has no yes
- **WHEN** an approver presses Open Claude Code — you agree to this handbook
- **THEN** that press says yes to its handbook and to its window with the version that was read, and asks for the prompt

#### Scenario: The prompt is copied in a browser
- **WHEN** the prompt dialog stands in a browser
- **THEN** it shows the prompt with Copy prompt, and says that Claude works while its window is open and that what it reads goes to Claude's maker

#### Scenario: A Claude agent that cannot be opened
- **GIVEN** a desktop app that reported that Claude Code could not be opened
- **WHEN** a person looks at the page or the prompt dialog
- **THEN** the plain sentence stands there, and Copy prompt is still there

### Requirement: People write to an agent in a window
A person who may write SHALL be able to write to an approved agent that works in a window. The message SHALL be kept until a window of the agent reads it, and it is talk: it makes no task, gives no yes and changes no right. Only the words of an answer SHALL stand in the outbox. Stopping an agent in a window MUST be refused, because nobody here can end a program on the computer of a person.

#### Scenario: A message waits for the window
- **GIVEN** an agent whose window is closed
- **WHEN** a person writes to it, and later its window starts
- **THEN** the page said that the message waits, and the order of the window says how many messages wait and which command reads them

#### Scenario: A message wakes an idle window
- **GIVEN** a window with the hook, which waits for work
- **WHEN** a person writes to the agent
- **THEN** the hook wakes it once with words of this program, and without those of the message

#### Scenario: A message comes while it holds a task
- **GIVEN** a window that holds a task and ended its turn
- **WHEN** a person writes to the agent
- **THEN** it wakes for the message, and still holds its task

#### Scenario: Two people write to a window
- **WHEN** two people write before the window reads
- **THEN** it gets both messages, each with who wrote it and its key, and an answer goes to exactly one

#### Scenario: Two windows read
- **GIVEN** an agent with two windows
- **WHEN** both read the messages
- **THEN** the first one has the message, and the second one hears that it was read before and has no answer

#### Scenario: Read and not answered
- **GIVEN** a window that read a message and was closed before it answered
- **WHEN** the next window reads, or a person looks at the page
- **THEN** both see that it was read then, and that it has no answer

#### Scenario: A window that was replaced
- **WHEN** a window whose place another one took reads or answers a message
- **THEN** it is refused, and nothing is marked

#### Scenario: Stop for a window
- **WHEN** a person says stop, go on, off or "interrupt" to an agent in a window
- **THEN** it is refused, and it says why

#### Scenario: The messages of somebody else
- **WHEN** the login of another agent, or of another space, reads or answers a message
- **THEN** it is refused in the same words as for one that does not exist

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

#### Scenario: An agent changes its own handbook
- **WHEN** an agent tries to write in its own handbook in this way
- **THEN** the approved version goes on to count, and its next window gets that one

#### Scenario: Somebody from outside
- **WHEN** somebody of another space opens or saves the handbook of an agent
- **THEN** it is refused in the same words as for an agent that does not exist

#### Scenario: What an agent may do
- **WHEN** somebody tries to change the file with the rights of an agent in this way
- **THEN** it is refused, and nothing is written
