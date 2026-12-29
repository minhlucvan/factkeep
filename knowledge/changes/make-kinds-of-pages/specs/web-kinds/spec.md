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

### Requirement: A list of pages can be used where it stands
A list of the pages in a place SHALL have New above it and + New below its last row, for whoever may write there. A number outside of a table SHALL have the name of its property. After a person changed a view, it SHALL say whether everybody sees it so or only they.

#### Scenario: A new page in a table
- **GIVEN** a place that gives its pages the kind Variety
- **WHEN** a person who may write presses New in its table and types "Open day" at once
- **THEN** a page of that kind is made there and opens beside the table, and "Open day" is its title

#### Scenario: Text in a new page beside its table
- **WHEN** they press Enter after the title and go on typing at once, also before the editor is there
- **THEN** each of these words is in the text of the page, and no key pressed a button

#### Scenario: A number on a card
- **WHEN** a page with Germination 95 stands on a card or in a line
- **THEN** "Germination 95" is written there, and not 95 alone

#### Scenario: A view that everybody gets
- **WHEN** a person who may write sets a filter
- **THEN** "Everybody sees this view so." stands beside it, and for whoever may only read it says "Only you see this view."

### Requirement: A page and a person are picked
A property that holds a page or a person SHALL be changed in a list of names, in a table and on a page. The list MUST have only the pages of the kind that the property names, if it names one, and get shorter as one types. No key and no bracket MUST be needed or shown, also when a value is refused.

#### Scenario: A page is picked and not typed
- **GIVEN** a property Supplier that leads to the kind Supplier
- **WHEN** a person opens it, types "hill" and presses Enter
- **THEN** Hillfoot Heritage is the value, stored as the same link as before

#### Scenario: Several people
- **WHEN** a person presses Choose several and takes Ana and Ruta
- **THEN** both are the value, and "Ana, Ruta" stands there

#### Scenario: No key on the screen
- **WHEN** a value of such a property does not fit
- **THEN** the page says "Supplier is a page: choose one from the list."
