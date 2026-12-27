# Spec Delta

## ADDED Requirements

### Requirement: The page of an agent is its handbook
The page of an agent SHALL show the whole handbook as its text. How to start the agent MUST stand before it only while nobody has started it.

#### Scenario: A new agent and one that has worked
- **GIVEN** an agent with an approved handbook that nobody has started
- **WHEN** a person opens its page, and again after it has finished a task
- **THEN** at first the page says how to start it before the handbook. Later the whole handbook is the text of the page, and what the agent did last stands below it

### Requirement: The first computer comes in where the steps are
The first step of a new space SHALL take the code that a computer shows, say which computer asks, and let it in or refuse it. The page MUST NOT show a code that waits, and typing a code alone MUST NOT let anyone in.

#### Scenario: Admin starts on a new computer
- **GIVEN** a new space, and a computer that asks to join it
- **WHEN** a person types the code of that computer into the first step, and says yes
- **THEN** between the two the step names the computer, and nothing is let in. After the yes it is in, and the step gets its tick as soon as admin is heard

### Requirement: One line asks for a new look
An approved page that others changed SHALL say in one line what changed, with "Still right" beside it. If the yes also covers something that the text does not show, "Still right" MUST come only after the person opened it.

#### Scenario: A value changed
- **GIVEN** an approved page on which others changed a value
- **WHEN** a person who may approve opens it
- **THEN** one line names the value as it was and as it is, with "Still right" beside it. Everything else opens on a press

#### Scenario: The line covers more than it can show
- **GIVEN** such a page whose yes also covers something that the text does not show
- **WHEN** a person opens it
- **THEN** the line says so in words, with "Look at 3 changes" in the place of the button. "Still right" comes only after they opened it

### Requirement: A page is kept by its id
The app SHALL know a page by its id and version, and not by its address. An old address SHALL lead to the page where it is now.

#### Scenario: A page moves while someone writes in it
- **GIVEN** a person who writes in a page that somebody else moves
- **WHEN** they save
- **THEN** the words are saved in the same page, the address is the new one, and nothing they typed is lost
