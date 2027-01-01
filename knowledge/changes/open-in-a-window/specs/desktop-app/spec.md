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
