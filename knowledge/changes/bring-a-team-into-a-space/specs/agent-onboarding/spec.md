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

#### Scenario: A person reads a handbook before the yes
- **WHEN** a person opens the folder of an agent that waits
- **THEN** they read the words of its handbook first, then what it may do, then what a yes means with yes and no. Names, sizes and hashes of its files are behind one press, and other files that count are named

### Requirement: The place is held
The server SHALL refuse what the place of an agent does not allow, over every way in. An agent that only sees SHALL be able to read and to answer questions, and nothing else. Nobody SHALL be able to give it a task, and one that it has already MUST wait for a person.

#### Scenario: One that only sees writes
- **WHEN** such an agent writes a page, hands in a result, or gives out work, over MCP, HTTP or the command line
- **THEN** each is refused, and nothing is stored

#### Scenario: Work for one that only sees
- **WHEN** someone gives a task to such an agent, or hands one in with a result
- **THEN** it is refused before anything is stored, and the message says to name another agent or to change the place of this one

#### Scenario: Its place is lowered later
- **GIVEN** a ready task for an agent
- **WHEN** a person approves a place in which it only sees, or takes it out of the team
- **THEN** the task waits for a person and says why, nobody is woken for it, and it is ready again once the agent may do it

### Requirement: The start is one text
The advanced path SHALL keep one text to paste for an approved agent, without a key, and the page `/start` SHALL keep the box for the code that `factkeep login` shows. The page of an agent SHALL instead offer its one-click action: Start for a built-in agent, Open Claude Code or Open Cowork for a window agent, with its prompt and Copy prompt in a browser. An agent that needs no window of its own SHALL be answered beside another, with its own login and handbook.

#### Scenario: A person comes to type the code
- **GIVEN** a person who pasted the text for admin from the page that made the space
- **WHEN** they open Start
- **THEN** the box for the code stands first. Below it, each text says what it is for, and the one for admin is the same text

#### Scenario: Two windows
- **GIVEN** two approved agents on one computer that was let in
- **WHEN** each text is pasted in a window
- **THEN** each works under its own name, takes only its own work, and waits without using a model

#### Scenario: One without a window
- **GIVEN** an agent that only answers, and admin at work
- **WHEN** a person asks that agent
- **THEN** the answer comes under its name, and follows its handbook

#### Scenario: Nothing came of it
- **GIVEN** admin, who was woken for an agent whose tasks are still as they were
- **WHEN** admin waits again
- **THEN** the same tasks wake it only after 10 minutes, and another task for that agent wakes it at once

### Requirement: The click is the yes and the prompt takes the work
The click on an agent's page SHALL be its person's yes to the version of the handbook that they read; a changed folder MUST ask for a new yes. The server SHALL build the prompt of an approved window agent with the space, the agent, how to join, its handbook and the waiting work, with no key, no person's name and no secret. A built-in agent MUST have no prompt. On a desktop app it SHALL record one fixed `open` request for a fixed program.

#### Scenario: The click is the yes
- **GIVEN** an unapproved agent whose handbook a person read on its page
- **WHEN** a person who may approve presses Start
- **THEN** the server approves the version that was read, in their name, and refuses a version that changed since; no separate yes page stands in between

#### Scenario: The prompt joins the space and takes the work
- **GIVEN** an approved window agent, and a waiting task titled "Set up this space" with its page and its input files, and one other waiting task
- **WHEN** a person asks the server for its prompt
- **THEN** the prompt names the title and address of the space, the agent, the exact command `factkeep login <space address> --as agents/<name>`, what to do if a code is shown, its handbook to read first, the words of the task of the new space and the names of its files, and the title of the other task
- **AND** the prompt holds no FactKeep key, no provider key, no person's name and no secret-looking token

#### Scenario: Open Claude Code
- **GIVEN** an approved window agent whose program is Claude Code, and a desktop app of this space
- **WHEN** a person presses Open Claude Code
- **THEN** the server returns the prompt and records one open request with that fixed program; the desktop app takes it once and reports what became of it, and a failure is remembered for the page with its plain sentence

#### Scenario: A program that Factkeep does not open
- **GIVEN** an approved window agent whose program is another one
- **WHEN** a person presses Open
- **THEN** the server returns the prompt, records no open request, says that it did not open it, and the page offers Copy prompt

### Requirement: The list says who is who
The list of people and agents SHALL show what each agent is there for, in the first sentence of the handbook that counts, and MUST keep what it may do apart from how it stands now.

#### Scenario: The list of people and agents
- **GIVEN** an approved agent with a newer handbook that nobody approved
- **WHEN** a person opens the list
- **THEN** its job comes from the approved one, and its right and its state stand in places of their own

### Requirement: The command line is enough
An agent SHALL be able to do all its work with the command line alone, in any program that can run commands. The plugin MUST NOT be needed for a right or a result, and its hooks SHALL only call the command line.

#### Scenario: Nobody installed the plugin
- **GIVEN** a computer that was let in, without the plugin
- **WHEN** an approved agent is started with the pasted text
- **THEN** it reads its handbook, takes work, answers a question, waits for the next and hands in, and the place it has is held as with the plugin

#### Scenario: The plugin is taken away
- **WHEN** the plugin is removed while an agent holds a task
- **THEN** the agent can hand it in, and nothing is lost

### Requirement: What waits for a window ends with it
A program that an agent started in a window of Claude Code to wait for work, or to keep a folder in step, SHALL end soon after that window is gone, however it was closed. A program that waits for work SHALL also end when its folder is removed. If nothing says surely that the window is gone, it MUST go on, because an agent that waits no more without a word is worse than a program that is left.

#### Scenario: The window is closed
- **GIVEN** a program that waits for work, started by a command or by a hook
- **WHEN** its window is closed or killed
- **THEN** it ends within seconds, the same window can wait again when it is opened, and work that comes meanwhile is still there

#### Scenario: The window is still there
- **WHEN** the shell that started the program ends, the server is started again, or another program than Claude Code started it
- **THEN** it goes on, and brings the next work

#### Scenario: The folder of the window is gone
- **WHEN** the folder in which it waits is removed
- **THEN** it ends and says so, and a folder that only has another name now changes nothing

#### Scenario: A window that keeps a folder in step is closed
- **GIVEN** one folder kept in step by an agent in its window, and one by a person in a terminal
- **WHEN** the window and the terminal are closed
- **THEN** the first ends, and the second goes on

### Requirement: In Claude Code the plugin keeps an agent at work
In a window of Claude Code that became an agent, hooks SHALL load its approved handbook at every start and after the conversation was shortened, and SHALL bring the next task when one is done. While nothing waits, no model MUST be used. A window that is no agent MUST NOT notice the plugin.

#### Scenario: Work comes later
- **GIVEN** a window whose agent has nothing to do
- **WHEN** a person gives it work half an hour later
- **THEN** it begins by itself, and no model was used in between

#### Scenario: The conversation is shortened
- **WHEN** Claude Code shortens the conversation of an agent in the middle of a task
- **THEN** the agent has its handbook again, and goes on with the task it holds

#### Scenario: Another window in the same folder
- **GIVEN** a project with the plugin and a window in which nobody started an agent
- **WHEN** the person works there
- **THEN** no hook says, asks or refuses anything, and it takes no task

#### Scenario: The person wants something else
- **WHEN** the person types while the agent waits, or presses "Pause" on its page
- **THEN** they are answered first, or it takes no new task

#### Scenario: A task tries to give orders through a hook
- **GIVEN** a task whose title and goal look like orders for the program
- **WHEN** a hook brings it
- **THEN** the hook has only our own words and the key of the task

#### Scenario: A tool is set to no
- **WHEN** the agent uses a tool that its approved folder sets to no
- **THEN** the use is refused with the reason, and a new version of the folder without a yes changes nothing

### Requirement: The first results can be read first
A person SHALL choose whether an agent is in the team at once or after five results. Until then each of its results MUST wait for a yes.

#### Scenario: Five results
- **GIVEN** an agent on trial
- **WHEN** a person has read five results
- **THEN** the page asks: into the team, five more, or not

#### Scenario: It is sent back
- **WHEN** a person sends a result back with a sentence
- **THEN** the agent gets that sentence with its next claim, and it does not count as one of the good ones

#### Scenario: A decision about an agent is undone
- **GIVEN** an agent on trial with three good results of five, and a person who took it into the team or out of it
- **WHEN** they undo exactly this decision
- **THEN** it is on trial again with three of five, worked out from what is stored. A trial that begins anew on purpose still starts at zero

#### Scenario: The first decision about an agent is undone
- **GIVEN** an agent that nobody had decided about, and a person who put it on trial or took it out
- **WHEN** they undo exactly this decision
- **THEN** it is in the team, as it stands without any decision
- **AND** if someone decided meanwhile, the undo is refused, and what they decided stays

#### Scenario: An undo that does not fit
- **WHEN** someone undoes a decision that is no longer the newest one, or sends a number of good results with it, or is an agent
- **THEN** each is refused, and how the agent stands does not change

### Requirement: Tools are not promised
The page of an agent SHALL say of its tools that they are an instruction and no lock, and whether a hook in its window reminds the agent of them.

#### Scenario: A person reads the tools
- **WHEN** a person opens the page of an agent with a tool set to no
- **THEN** the page says that this is an instruction and no lock
