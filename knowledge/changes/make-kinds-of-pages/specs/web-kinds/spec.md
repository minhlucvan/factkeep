# web-kinds

## ADDED Requirements

### Requirement: The map shows how the kinds hang together
The page Kinds SHALL show each kind as a card with what it has, on a map and in a list. A line SHALL lead from a property to the kind that it names, and a dashed one to Task from a kind that makes tasks. A person who may write can move a card, and everybody sees it there.

#### Scenario: Lines of the map
- **GIVEN** a kind Variety whose Supplier leads to suppliers, and that makes a task
- **WHEN** someone opens Kinds
- **THEN** a line leads from the row Supplier to the card of that kind, and a dashed one to Task

#### Scenario: Cards without a place
- **WHEN** kinds are there whose cards nobody moved
- **THEN** each has a place of its own, and no card covers another one

#### Scenario: One card is moved
- **WHEN** a person moves one card to where it covers no other
- **THEN** all other cards stay where they are

### Requirement: The page of a kind has four tabs
The page of a kind SHALL show below its text what it has, what it does, how a new one begins and its pages. What Factkeep itself needs MUST have a lock and no way to change it. Whoever may only read MUST see no button that changes something.

#### Scenario: What is allowed stands beside each property
- **WHEN** a property has choices, limits, a kind that it leads to, or is needed
- **THEN** that stands beside its name in plain words, and can be changed there by whoever may write

#### Scenario: Limits in words
- **WHEN** a person writes "0 to 100", "from 5", "up to 9" or nothing
- **THEN** these are the limits, and anything else changes nothing and says what can be written

#### Scenario: Something is taken off
- **WHEN** a person takes a property or a sentence off
- **THEN** it can be put back in one step, and no page lost a value

### Requirement: A sentence says honestly what happens
A sentence of a kind SHALL have a switch only if it happens by itself. A sentence without a rule MUST say that it is a note, and one whose rule waits MUST say that it needs a yes.

#### Scenario: A sentence that no program can do yet
- **WHEN** a person writes "When Stock falls below 100 g, make a task" and no agent made a rule of it
- **THEN** the sentence stands there as a note, without a switch, and the page says that nothing happens by itself

### Requirement: A kind begins with a sentence or empty
A person SHALL be able to begin an empty kind and give it a name, or say it in one sentence. The field for the sentence MUST go away as soon as the kind has something. A ready-made set can be taken back in one step, and what stays then says why.

#### Scenario: A new kind in the app
- **WHEN** a person presses New kind and writes "A customer has an address and a next visit."
- **THEN** the page has these two things, and the field for the sentence is gone
