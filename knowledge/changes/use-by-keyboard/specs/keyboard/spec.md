# keyboard

## ADDED Requirements

### Requirement: One list of commands

The keys, the box to find, the hint, the menus and the list of keys SHALL come from one list. A key that the list does not name MUST do nothing.

#### Scenario: The list of keys is right

- **WHEN** a person presses `?`, with the side list shown or hidden
- **THEN** each key that works at this place stands there with what it does, and no other

#### Scenario: Two commands want one key

- **WHEN** two commands that can hold at one place have the same key, or one has a key that begins the chain of the other
- **THEN** a check fails and names both

### Requirement: A beginner needs four keys

A person SHALL be able to do each thing that the page in front can do with the box to find, the arrow keys, `Enter` and `Esc`. The box SHALL show the key of each command.

#### Scenario: Renaming a page without knowing its key

- **GIVEN** a person on a page who may change it
- **WHEN** they open the box, type "ren" and press `Enter`
- **THEN** the name of the page can be written, and the box had shown the key for it

### Requirement: Going, moving and doing

A person SHALL be able to go to each main place, and to begin each main thing of a page, with at most three presses. In each list, one press SHALL move to the next entry or the one before. A person SHALL always see where the keyboard is.

#### Scenario: From Today to a task and back

- **GIVEN** a person at Today, without a pointer
- **WHEN** they go to the tasks, move to the third one, open it and press Escape
- **THEN** the keyboard is on the third task again

#### Scenario: An entry goes away

- **WHEN** the entry that has the keyboard leaves the list
- **THEN** the next one has it, or the last one if there is no next

### Requirement: A chain says what can come next

After the first key of a chain, a hint SHALL show each key that can come next and what it does, unless the next key comes first. The hint MUST stay until a key, or until the chain ends. A chain MUST end without doing anything when the person presses `Esc`, clicks, begins to write, or leaves the page or the window.

#### Scenario: Someone forgot the second key

- **WHEN** a person presses `G`, waits for a minute, and then presses `T`
- **THEN** the hint showed the places all the time, and Today opens

#### Scenario: A key that leads nowhere

- **WHEN** a person presses `G` and then a key that is not in the hint
- **THEN** nothing is done, and the hint stays

#### Scenario: Someone turns to something else

- **GIVEN** a person who pressed `G` and sees the hint
- **WHEN** they click into a text, or go to another window and come back, and then press `T`
- **THEN** the hint is gone, Today does not open, and in the text there is a "t"

### Requirement: Keys that stay out of the way

A single letter MUST do nothing while someone writes, puts a letter together, or has a menu or a dialog open. Keys of the browser, the system and a screen reader MUST stay theirs. A person SHALL be able to turn single letters off, and everything MUST still be possible then.

#### Scenario: A word in Vietnamese

- **WHEN** a person types "đường" into a page, a box or the title
- **THEN** each letter is there once, and no command ran

#### Scenario: Letters are off

- **GIVEN** a person who turned single letters off
- **WHEN** they press `G` and `T`
- **THEN** nothing is done, and the box to find still goes to Today

### Requirement: A held key counts once

A key that is held down SHALL count as one press for each command that gives a yes or a no, gives or ends a task, shares, invites, gives a right, connects something or deletes. The next one MUST need a new press.

#### Scenario: The key for the yes is held down

- **GIVEN** a person at Today with three things that wait
- **WHEN** they hold down the key that gives a yes
- **THEN** at most the first one is decided, and the other two wait until the key is let go and pressed again

### Requirement: The same again

A person SHALL be able to do their last change again on the entry where the keyboard is. A yes, a no, and what gives something to others or takes it away MUST NOT be repeated so.

#### Scenario: One property on several pages

- **GIVEN** a person who set a property of one page in a list
- **WHEN** they move to the next page and press `.`
- **THEN** that page has the same value, as a version of its own by this person

### Requirement: A macro stops before what matters

A macro SHALL do the commands that one person recorded, with the rights of that person and no others. It MUST stop before it approves, refuses, gives or ends a task, shares, invites, gives a right, connects something or deletes, and MUST say where it stopped.

#### Scenario: A yes in the middle

- **GIVEN** a macro that was recorded while a person set a property, said yes and went on
- **WHEN** they play it on another page
- **THEN** the property is set, nothing is approved, and the app says that the yes is theirs to give

#### Scenario: A letter that is taken

- **WHEN** a person wants to keep a macro under `R` or `Q`
- **THEN** the app says that these two record and play the last one, and asks for another letter

#### Scenario: Another place

- **WHEN** a macro comes to a command that this place does not have
- **THEN** it stops, says which one, and does none of the rest

### Requirement: Agents read the same list

Each control with a key SHALL say it to a program that reads the page. The list SHALL have an address, in Markdown and JSON, that names for each command its key, its place, the least role, and the call over MCP or in the terminal if there is one. The list MUST NOT give a right.

#### Scenario: An agent in a browser

- **WHEN** an agent that may only read opens the list and uses the key of a command that needs more
- **THEN** the list said which role it needs, and nothing is changed
