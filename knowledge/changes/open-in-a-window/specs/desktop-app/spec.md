# Spec Delta

## ADDED Requirements

### Requirement: Opening the app is enough
The app SHALL start a server on this computer, make its first space when there is none, sign its window in, and show the space's Home, without a terminal, a key or an address. The server SHALL answer only this computer.

#### Scenario: The first start
- **GIVEN** a computer on which Factkeep never ran
- **WHEN** a person opens the app
- **THEN** the window shows Home of one local space, and asks for no folder, name, key, terminal, code or agent

#### Scenario: A later start
- **GIVEN** an app with a space
- **WHEN** it is opened again
- **THEN** the window shows that space at the same address as before, and asks for no key

#### Scenario: The port is taken
- **WHEN** another program already listens on the port of the app
- **THEN** the app starts no server, and names the port and what to do

#### Scenario: A server already runs on the folder
- **GIVEN** a server that a person started on the folder of the app
- **WHEN** the app is opened and quit
- **THEN** the window used that server, and it still runs

### Requirement: Agents do not need the window
Closing the window SHALL NOT stop the server. Quitting SHALL stop the server that the app started, and MUST ask first while an agent holds a task.

#### Scenario: The window is closed
- **WHEN** a person closes the window while an agent works
- **THEN** the agent hands its result in, and opening the window shows it

#### Scenario: Quitting while an agent works
- **WHEN** a person quits while an agent holds a task
- **THEN** the app names the agent, and the server stops only after a yes

#### Scenario: The shell ends by a fault
- **WHEN** the shell is killed and opened again
- **THEN** nothing that the server confirmed is lost, and only one server runs on the folder

### Requirement: A page has no right over the computer
No page in the window SHALL reach a command of the shell. The window SHALL go only to the own server and to servers that the person added.

#### Scenario: A page calls the shell
- **WHEN** a script in a page calls any command of the shell
- **THEN** it is refused, and nothing happens on the computer

#### Scenario: A link to another site
- **WHEN** a person follows a link to an address that they did not add
- **THEN** it opens in the browser of the system, and the window stays where it was

#### Scenario: The link that signs in is used twice
- **WHEN** somebody opens the link of the window again
- **THEN** it is refused

### Requirement: One click starts an agent or opens a program
The app SHALL carry out only the fixed requests that its own server records for its window: start a built-in agent's runner on this Mac with the bundled `factkeep`, or open one of a fixed set of programs with a prompt. A page SHALL reach these only through its server. A request MUST NOT name a command, a path or another server, and a page MUST NOT call the shell.

#### Scenario: Start on the desktop
- **GIVEN** the Factkeep app is open on a Mac and its window is signed in
- **WHEN** a person clicks Start on an approved built-in agent's page
- **THEN** the page asks its server, the app runs `factkeep runner setup <agent> <address>` with no terminal and no question, with the default daily limit and a login of this computer (never the person's key), tries the walls, writes the runner and its LaunchAgent, and reports the agent as working by itself

#### Scenario: Open Claude Code from the agent page
- **GIVEN** the app is open and an approved agent works in Claude Code
- **WHEN** a person clicks Open Claude Code on its page
- **THEN** the page asks its server for the prompt, the app opens Claude Code with that prompt in a new window, and the prompt holds no key of Factkeep or of a provider

#### Scenario: Claude Code is not there
- **WHEN** Claude Code is not on this Mac, or it does not open
- **THEN** the app opens nothing else and reports one plain sentence that says what to do next, and the page offers Copy prompt

#### Scenario: Cowork takes the prompt on the clipboard
- **WHEN** a person clicks Open Cowork on an approved Cowork agent's page
- **THEN** the app puts the prompt on the clipboard and brings the Claude app forward; a missing app gives a plain sentence and leaves Copy prompt

#### Scenario: A server on another computer
- **GIVEN** a space on a server that runs on another computer, and the app of this Mac signed in to its own server
- **WHEN** someone on that other computer asks to start a built-in agent or open a program
- **THEN** this Mac's app does nothing and prepares nothing for that space, and the page of that server says plainly that a built-in agent works in the Factkeep app on a Mac and offers Claude

#### Scenario: The app cannot prepare it
- **WHEN** the runner cannot be prepared on this Mac, such as because the DeepSeek key is not in Vault, Node.js is missing, or a wall does not hold
- **THEN** the app starts nothing, reports one plain sentence that says what is wrong and what to do next, and the page shows it with Start again

#### Scenario: A request names a program that is not the app's
- **WHEN** a request names a program other than Claude Code, Claude Cowork or Codex, or a kind that is not a runner start or an open
- **THEN** the app opens nothing and runs nothing, and reports one plain sentence why not

### Requirement: The app says when something waits
While the window is closed, the app SHALL show a notice of the system when something waits for a yes of this person. The notice MUST NOT show the text of a page.

#### Scenario: An agent hands in a page
- **GIVEN** a closed window, and a person who allowed notices
- **WHEN** an agent hands in a page that this person may approve
- **THEN** a notice names who asks, and choosing it opens that page

### Requirement: A page is asked for before the click
When a pointer or the keyboard rests on a link to a page of the same space, the app SHALL ask for that page. This MUST NOT count as having looked at it, and an answer that got old meanwhile MUST NOT be shown as the newest.

#### Scenario: A page is asked for before the click
- **WHEN** a person rests on a link to a page and then presses it
- **THEN** the page was asked for before the press, and once, and it counts as seen only after the press
