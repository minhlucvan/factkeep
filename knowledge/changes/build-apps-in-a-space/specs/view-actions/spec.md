# Spec Delta

## ADDED Requirements

### Requirement: An action says beforehand what it may change
An action SHALL name the kinds and properties that it changes and the kinds that it begins. It MUST NOT change anything else, whatever a script gives back.

#### Scenario: A script gives more
- **WHEN** a script gives back a property that the action does not name
- **THEN** nothing is changed, and the answer names the property

#### Scenario: An action wants more
- **WHEN** a new version of an action names one property more
- **THEN** it needs a new yes, and the question names that property

### Requirement: Who presses does it
An action MUST be done with the rights of whoever pressed, as an ordinary change with its history, limits and policies.

#### Scenario: Not theirs to change
- **WHEN** somebody who may read and not write a Variety opens the seed counter
- **THEN** they see the stock, the button says why it cannot be pressed, and a call past the button is refused

#### Scenario: Who did it
- **WHEN** Ana sells 20 g
- **THEN** the history of the Variety says Ana, "with Seed counter"

#### Scenario: Nobody pressed
- **WHEN** a view opens, is drawn again or is tried
- **THEN** no action is done

#### Scenario: An agent does it
- **WHEN** an agent does an action by its name
- **THEN** its own rights and mandates count, and if none covers it, it stands as a suggestion

### Requirement: An action is done once and as a whole
All changes of an action SHALL be one commit. The same press MUST NOT be done twice.

#### Scenario: Pressed twice
- **WHEN** the same press arrives twice
- **THEN** the stock goes down once, and there is one Sale

#### Scenario: Sold out in between
- **GIVEN** 30 g on the screen of two people
- **WHEN** both sell 20 g
- **THEN** the second one gets "There are only 10 g left", and there is one Sale

#### Scenario: Undo
- **WHEN** Ana takes back the sale and nobody changed the stock since
- **THEN** both changes are taken back as new versions

### Requirement: A rule does an action only within a mandate
A rule of a kind SHALL do an action by itself only if a mandate covers it. Without one it MUST make a task that holds the action, ready for a person.

#### Scenario: Within the limit
- **GIVEN** a mandate for orders up to 200
- **WHEN** a rule would order for 150
- **THEN** it is done, and Today shows it under that mandate

#### Scenario: Over the limit
- **WHEN** it would order for 300
- **THEN** nothing is ordered, and a person finds a task with the order to press

#### Scenario: The giver may no longer approve
- **WHEN** whoever gave the mandate loses that right
- **THEN** the rule only makes tasks from then on
