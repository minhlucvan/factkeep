# Spec Delta

## ADDED Requirements

### Requirement: An app is screens of views and nothing more
An app SHALL be a view with screens that opens at an address of its own. It MUST have no login, no rights and no data apart from those of the space.

#### Scenario: It opens
- **WHEN** a person opens the seed counter on a phone
- **THEN** they see its first screen without the side list, with its name and a way back to Factkeep

#### Scenario: Without a login
- **WHEN** somebody without a login opens the address
- **THEN** they get the login of Factkeep, and not the name of the app

#### Scenario: The same data
- **WHEN** Ana sells 20 g in the app
- **THEN** the page of that Variety shows the new stock to Ben without a reload

### Requirement: An app cannot pass for Factkeep
Around an app its name SHALL always stand, drawn by Factkeep. A yes, a login or a question for rights MUST never stand inside an app.

#### Scenario: Words that ask for a password
- **WHEN** an action of an app has a field whose name asks for a password or a key
- **THEN** it is refused when it is written

### Requirement: An app can be given to another space
A person SHALL be able to give an app to another space with the kinds, views and scripts that it needs, and without pages.

#### Scenario: Given on
- **WHEN** an app comes into another space
- **THEN** it stands there as one change that waits for a yes, with a note of where it came from, and no page and no name of a person of the first space is in it
