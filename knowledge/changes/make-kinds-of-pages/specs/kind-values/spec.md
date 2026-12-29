# Spec Delta

## ADDED Requirements

### Requirement: A value that does not fit is not taken
A new or changed value of a page of a kind MUST NOT be stored if the kind does not allow it, and the answer SHALL say in words what fits. If the value came alone or in a hand-in, nothing of that write SHALL be stored. If it came with the text of a page that is saved, the text SHALL be saved with the value of before.

#### Scenario: A number that is too large
- **GIVEN** a kind whose Germination goes from 0 to 100
- **WHEN** someone writes 120
- **THEN** it is refused with "Germination goes from 0 to 100", and the page has no new version

#### Scenario: Each kind of value
- **WHEN** a wrong choice, a word for a number, a day that is none, and a page of another kind are written
- **THEN** each is refused with its own sentence. An older word of a choice, and a page that nobody knows yet, are taken

#### Scenario: Something needed is taken away
- **WHEN** someone empties a value that is needed
- **THEN** it is refused. A new page without it is taken, and says that it is needed

#### Scenario: A bad value costs no text
- **WHEN** a person or an agent saves a page with new words and a value that does not fit
- **THEN** the words are saved, the value of before stands there, and the answer names the value that was not taken and what fits. If the value was the only change, the save is refused

### Requirement: The rule is the same at every way in
The app, HTTP, MCP, the command line, a hand-in of an agent and a folder that is followed MUST ask the same rule.

#### Scenario: The same value on every way
- **WHEN** the same value that does not fit comes over each of these ways, alone and in a whole text
- **THEN** each is refused with the same words, and no way has stored it

#### Scenario: A draft goes to its place
- **GIVEN** an agent whose pages wait for a yes
- **WHEN** it changes its draft by the key of the draft, or a person puts the draft at another place than it named, and the value does not fit there
- **THEN** it is refused, and nothing stands at that place

#### Scenario: A file in a folder that is followed
- **WHEN** a person writes such a value into a file
- **THEN** the round leaves the file as it is and says why, and takes all other files

### Requirement: What stands there stays
A later rule MUST NOT change or refuse what a page has already. Such a value SHALL be marked, and MUST NOT stop another change of that page.

#### Scenario: A rule comes later
- **GIVEN** a page with 120, and a rule from 0 to 100 that came after it
- **WHEN** someone opens the page, and changes its text and another value
- **THEN** 120 is marked with what fits, both changes are taken, and 120 stands there as before

#### Scenario: A page comes back from the trash
- **GIVEN** a page in the trash with a value that a later rule does not allow
- **WHEN** a person takes it out
- **THEN** it is there as it was. Another value that does not fit is refused

#### Scenario: A page with old values that nobody can write
- **GIVEN** a page with such a value under an older word, in many lines, or twice
- **WHEN** a person saves it with new words and a bad value
- **THEN** the words are saved, and those lines stand there as they were

#### Scenario: A person takes something back
- **WHEN** a person takes back a yes, or what a mandate did, and an older value comes back that does not fit now
- **THEN** it stands there as it was before, and is marked

#### Scenario: Random pages and rules
- **WHEN** random pages, rules and edits meet
- **THEN** an edit is refused exactly if it brings a value that does not fit, and no other value changes
