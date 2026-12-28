# Spec Delta

## ADDED Requirements

### Requirement: A yes stays with the page
A decision SHALL count for its version also after the page moved, with the same check of who made it. It MUST NOT count for another page that has the address now.

#### Scenario: An approved page moves
- **GIVEN** a page that a person approved in the review app, with a seal
- **WHEN** it moves, and someone asks how it stands
- **THEN** it is approved by the same person at the same time, and the seal holds

#### Scenario: A new page has the address
- **GIVEN** an approved page that moved, and a new page with its old address and the same words
- **WHEN** someone asks how the new page stands
- **THEN** it waits, and nothing says that a version of it was approved. After a yes to it, both pages are approved, each with its own decision and its own comments

#### Scenario: An agent copies a decision
- **WHEN** an agent writes the decision about one page to the place for another
- **THEN** the other page still waits

### Requirement: Power needs a yes in its place
A place gives power if agents work by what stands there: the handbook, a page that says how work is done, a playbook, a tip, a plugin and an agent. In such a place only a decision SHALL count that was made after the page came there. Until then the page MUST have no more effect than one that nobody approved.

#### Scenario: An approved page moves into the handbook
- **GIVEN** an approved page outside the handbook
- **WHEN** a person moves it to `handbook/prices`, and an agent starts before anybody said yes there
- **THEN** the person was told before the move, the page waits, and the agent does not get it as a rule

#### Scenario: A rule moves to a wider scope
- **WHEN** the page that says how work is done in `sales` moves to the top of the space
- **THEN** it waits for a new yes, and no agent works by it before

#### Scenario: A page leaves such a place
- **WHEN** a person moves an approved page out of the handbook
- **THEN** it keeps its yes, and agents no longer start with it
