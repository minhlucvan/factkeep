# Spec Delta

## Purpose

How an approved bundle brings pages into the app, without bringing code that runs in the browser of a person.

## ADDED Requirements

### Requirement: An approved bundle brings its pages
A bundle SHALL be able to name pages, each with a title and a part of the app that it shows. A page SHALL stand in the app of its space from the approval on, and go when the approval is taken back.

#### Scenario: The bundle is approved
- **GIVEN** a bundle with a page that waits for a yes
- **WHEN** a person approves it
- **THEN** the page stands in the app of that space, and in no other space

#### Scenario: The bundle is taken back
- **GIVEN** a bundle whose agent is at work
- **WHEN** a person takes the approval back
- **THEN** its page is gone and its agent stops, and the messages and results are still there

#### Scenario: A part that the app does not have
- **WHEN** someone hands in a bundle with a page that shows an unknown part
- **THEN** it is refused, and the message names the parts that there are

### Requirement: A bundle brings no code for the browser
A page of a bundle MUST NOT hold a script, a style, HTML or an address to load something from. Its title SHALL be shown as plain words.

#### Scenario: A title with a script
- **WHEN** a bundle has a title that holds HTML with a script
- **THEN** the app shows its letters, and nothing runs

#### Scenario: A page with a script
- **WHEN** someone hands in a bundle whose page has a field for a script or an address
- **THEN** it is refused by the name of that field

### Requirement: The page of a harness shows its agents
The part `agents` SHALL list the agents of the harness of that bundle: what each does now, its runner and when that was last seen, and the tokens of the day with the limit. The limits MUST be shown only to read.

#### Scenario: Three agents
- **GIVEN** an agent at work, one that waits, and one whose runner is off
- **WHEN** a person opens the page
- **THEN** each of the three says so, with its tokens of the day and its limit

#### Scenario: An agent stopped by itself
- **GIVEN** an agent that reached its limit
- **WHEN** a person opens Today
- **THEN** it stands there with the reason and the name of its computer

#### Scenario: No agent yet
- **GIVEN** an approved bundle that no computer allows
- **WHEN** a person opens the page
- **THEN** it says what to type on a computer to allow it
