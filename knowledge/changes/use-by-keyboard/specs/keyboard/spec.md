# keyboard

## ADDED Requirements

### Requirement: One list of commands

The keys, the box to find, the menus and the list of keys SHALL come from one list. A key that the list does not name MUST do nothing.

#### Scenario: The list of keys is right

- **WHEN** a person presses `?`
- **THEN** each key that works at this place stands there with what it does, and no other

#### Scenario: Two commands want one key

- **WHEN** two commands that can hold at one place have the same key
- **THEN** a check fails and names both

### Requirement: Going, moving and doing

A person SHALL be able to go to each main place, move through each list and do the main thing of a page with at most three presses, and always see where the keyboard is.

#### Scenario: From Today to a task and back

- **GIVEN** a person at Today, without a pointer
- **WHEN** they go to the tasks, move to the third one, open it and press Escape
- **THEN** the keyboard is on the third task again

#### Scenario: An entry goes away

- **WHEN** the entry that has the keyboard leaves the list
- **THEN** the next one has it, or the last one if there is no next

### Requirement: Keys that stay out of the way

A single letter MUST do nothing while someone writes, puts a letter together, or has a menu or a dialog open. Keys of the browser and the system MUST stay theirs. A person SHALL be able to turn single letters off.

#### Scenario: A word in Vietnamese

- **WHEN** a person types "đường" into a page, a box or the title
- **THEN** each letter is there once, and no command ran

### Requirement: A yes needs two presses

A key MUST NOT approve, refuse, remove or end anything by itself. It SHALL go to the button, and a second press does it.

#### Scenario: A key is held down

- **WHEN** a person holds the key for the yes, or `Enter` after it
- **THEN** nothing is decided before they let go and press again

### Requirement: Agents read the same list

Each control with a key SHALL say it to a program that reads the page. The list SHALL have an address, in Markdown and JSON, that names for each command its key, its place, the least role, and the call over MCP or in the terminal if there is one.

#### Scenario: An agent in a browser

- **WHEN** an agent that may only read opens the list and uses the key of a command that needs more
- **THEN** the list said which role it needs, and nothing is changed
