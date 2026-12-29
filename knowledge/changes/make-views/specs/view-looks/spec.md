# Spec Delta

## ADDED Requirements

### Requirement: Looks are made by us and put together freely
A view SHALL be drawn with looks that Factkeep has. In these looks nothing that a page or a view says MUST ever run.

#### Scenario: Three numbers side by side
- **WHEN** a view holds columns with a number in each
- **THEN** they stand side by side, and below each other on a narrow screen

#### Scenario: Something that would run
- **WHEN** a value or a title holds HTML or a script
- **THEN** it is shown as plain words

#### Scenario: A look that does not fit
- **WHEN** a line is drawn from something without days or numbers
- **THEN** it is refused, and the answer names looks that would fit

### Requirement: Everybody can use a look
Each look MUST work with a keyboard, with a screen reader, in light and dark, and at 320 points wide. No look SHALL say something by colour alone.

#### Scenario: A chart as a table
- **WHEN** somebody opens the menu of a chart
- **THEN** they can show the same numbers as a table

#### Scenario: A narrow screen
- **WHEN** a page with every look is opened at 320 points
- **THEN** the page itself does not move sideways

### Requirement: A person changes a block without a form
On a block a person SHALL be able to choose another look that fits, set what can be set, and say in their own words what should be different.

#### Scenario: Another look
- **WHEN** a person chooses bars instead of a table
- **THEN** this page shows bars of the same rows, and other pages stay as they are

#### Scenario: Said in words
- **WHEN** a person writes "only from Moss Nursery" on a block
- **THEN** an agent of the space gets it with the view and the page, and its draft stands there for this person
