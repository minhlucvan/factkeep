# tour Specification

## Purpose

An optional, three-minute walkthrough from Home that helps a person understand pages, history and approvals without adding data or setup to their space.

## Requirements

### Requirement: Home offers a three-minute tour without crowding the everyday page
A new space's Home SHALL show a **Get started** section with a **Take the 3-minute tour** link to `/tour`. A space with a page of its own SHALL list its pages first and keep a quiet **Take the 3-minute tour** link below them, with no Get started section. The tour entry MUST NOT add an account, sign-in, key, folder or assistant setup.

#### Scenario: A new space offers the tour
- **GIVEN** a new personal space
- **WHEN** Home is opened
- **THEN** Get started stands with “Take the 3-minute tour” linking to `/tour`, and no account, sign-in, key or assistant setup appears

#### Scenario: A returning space keeps the tour within reach
- **GIVEN** a personal space with a page of its own
- **WHEN** Home is opened
- **THEN** its pages are listed before a quiet tour link, and no Get started section stands there

### Requirement: The tour has five steps and ends at Home or a first page
The tour at `/tour` SHALL show five steps in order: Welcome to Factkeep, Write anything, Every page keeps its story, Helpers ask first, Make it yours. It SHALL show “Step n of 5”, about 3 minutes, Back, Next before the last step, and Skip tour to Home. The last step SHALL offer Back to Home and, to someone who may write, Write your first page.

#### Scenario: The tour starts at Welcome to Factkeep
- **GIVEN** the tour
- **WHEN** it is opened
- **THEN** it says “Step 1 of 5” and “about 3 minutes”, starts with “Welcome to Factkeep”, links “Skip tour” to Home, has a disabled Back and offers Next

#### Scenario: The tour has five steps in order
- **GIVEN** the tour
- **WHEN** each of its five steps is drawn
- **THEN** it says “Step 1 of 5” through “Step 5 of 5” and its headings are Welcome to Factkeep, Write anything, Every page keeps its story, Helpers ask first and Make it yours, in that order

#### Scenario: The tour ends at Home or a first page
- **GIVEN** the last step of the tour and a person who may write
- **WHEN** the step is drawn
- **THEN** Back to Home links to `/home`, Write your first page is offered, and no Next button stands there

### Requirement: The tour asks for nothing
The tour SHALL be a read-only guide over the app. It MUST NOT ask for an account, sign-in, key, folder or assistant. Someone who may only read SHALL be able to take the whole tour and MUST see no write action at the end.

#### Scenario: The tour asks for no setup
- **GIVEN** the tour
- **WHEN** any of its five steps is drawn
- **THEN** no sign-in form, key, account prompt, assistant setup or marketplace link appears, and there is no form to send

#### Scenario: Someone who may only read can take the tour
- **GIVEN** a person who may only read
- **WHEN** the last step is drawn
- **THEN** Back to Home links to `/home` and no Write your first page action stands there
