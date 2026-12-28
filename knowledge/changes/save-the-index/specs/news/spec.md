# Spec Delta

## Purpose

How a browser or a program learns that something changed, over one open line or by asking, without missing anything and without learning more than it may.

## ADDED Requirements

### Requirement: One line tells of all spaces
A signed-in browser SHALL get the news of all its spaces over one open line. Each message names a space, the commit up to which it tells, and the ids and addresses of what changed. It MUST NOT hold a title, a text or a value. A reader of the news who then reads SHALL find what it told of.

#### Scenario: An agent saves
- **GIVEN** a browser with an open line
- **WHEN** an agent saves a page
- **THEN** the line names this page within a second, and a list that is read then has the change

#### Scenario: Someone watches the line
- **GIVEN** a page with a rare word as its title
- **WHEN** it is saved while lines are open
- **THEN** the word is in no message, unless it stands in the address of the page

#### Scenario: Locks come and go
- **WHEN** tasks are claimed and their locks change
- **THEN** the line tells of the tasks and not of the locks

### Requirement: Many changes are told as one
If several things change before a line takes the next message, they SHALL come as one, with each page once. Beyond 100 pages the message names none and says that more changed. A line gets at most 10 messages a second for each space.

#### Scenario: Someone saves without pause
- **WHEN** one page is saved 200 times in a second
- **THEN** the line gets at most 10 messages, and the last names the last commit

#### Scenario: A folder is brought in
- **WHEN** 5,000 pages are written at once
- **THEN** the line says that much changed, and gives no list that is quietly cut

### Requirement: A slow reader holds nobody up
A line whose reader takes nothing SHALL cost no more memory with each change and SHALL NOT delay a save or another line. When it reads again, it SHALL get one message for all that it missed. After 30 seconds without taking anything the line is closed.

#### Scenario: Some laptops sleep
- **GIVEN** 100 open lines, of which 50 take nothing
- **WHEN** many people save for 20 seconds
- **THEN** the other 50 are told as fast as before, and the memory of the server does not grow with the changes

### Requirement: Nothing is missed after a break
Each message SHALL carry a mark, with which a line that broke goes on. If a message has several events, only the last one MUST carry it, so that nobody has the mark who has not heard all of them. What changed meanwhile MUST be told, joined into one message. If the store is older than the mark, or the mark is from another store or from before the last start of the server, the line SHALL say that everything has to be read again.

#### Scenario: The line breaks for a minute
- **GIVEN** a line that broke after commit 812, and three changes since
- **WHEN** the browser comes back with its mark
- **THEN** it hears of all three, and of nothing twice as if it were new

#### Scenario: The line breaks inside a message
- **GIVEN** a browser with two spaces, and a message that tells of a change in each
- **WHEN** the line breaks after the first of the two, and the browser comes back
- **THEN** it hears of the second one

#### Scenario: A page moves while the line is broken
- **GIVEN** a page that was last written long before the line broke
- **WHEN** it moves to another address, and the browser comes back
- **THEN** it hears of this page, although the page has no new version

#### Scenario: The server went back to a backup
- **GIVEN** a program with a mark of commit 900
- **WHEN** it comes back to a server whose store ends at 700
- **THEN** it is told to forget what it has and read again, and does not wait for commit 901

### Requirement: Whoever hears nothing can ask
The line SHALL say something at once when it opens, and then at least every 8 seconds, so that a browser notices when a network holds it back. The same news SHALL be there by asking and waiting, with the same marks, so that a change between the two ways loses nothing.

#### Scenario: A network holds everything back
- **GIVEN** a proxy that passes on nothing until an answer ends
- **WHEN** a browser opens the line, hears nothing for 5 seconds, and asks and waits instead
- **THEN** it hears of the next change, and of what changed in between

#### Scenario: The line works again
- **WHEN** the browser goes back from asking to the line with its last mark
- **THEN** no change is lost between the two

### Requirement: Lost access ends the news
When a key ends, a person signs out or is taken out of a space, the line SHALL say within two seconds that this space is over, and SHALL tell nothing more of it. If it was the last space, the line closes. A changed role is told too. The reason and who did it MUST NOT be told.

#### Scenario: A person is taken out of one of two spaces
- **GIVEN** a browser with two spaces on one line
- **WHEN** a manager ends the access to one, and someone saves there right after
- **THEN** the line says that this space is over and never names that save, and news of the other space goes on

#### Scenario: The person signs out in another tab
- **WHEN** a person signs out while a line is open
- **THEN** the line ends within two seconds, also if their key is still good

#### Scenario: A role changes
- **GIVEN** a person with an open line
- **WHEN** a manager gives them another role in this space
- **THEN** the line names the space and the new role, and whoever comes back with a mark from before is told too

#### Scenario: Someone without a login opens the line
- **WHEN** a request without a good key or login asks for the line
- **THEN** it is refused as any other read, and no line opens

### Requirement: Open lines take no place from work
An open line SHALL NOT take a place of those that work. One login SHALL have at most 8 lines; the next is refused with what to do. When the server stops, it SHALL close the lines at once and tell browsers to come back at different moments.

#### Scenario: A thousand people look
- **GIVEN** 1,000 open lines
- **WHEN** someone opens a page and saves it
- **THEN** both are done as without the lines

#### Scenario: The server is told to stop
- **GIVEN** open lines
- **WHEN** the server gets the signal to stop
- **THEN** it stops within a few seconds, and no line holds it for the whole time of grace
