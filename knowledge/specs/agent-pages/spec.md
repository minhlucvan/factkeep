# agent-pages Specification

## Purpose

What an agent or another program reads when it opens the address of a page of the web app, so that it sees the same as a person.

## Requirements

### Requirement: The text shows where work belongs
The text of the board SHALL name the scope of each task that has one, and the text of a task its scope and the pages that applied, with their versions and whether each was approved at the claim. The address SHALL narrow the board to a scope as on the page.

#### Scenario: An agent looks up the rules of a task
- **WHEN** an agent and a person open the address of the same claimed task with a scope
- **THEN** both get the same scope, pages, versions and approvals

#### Scenario: An agent reads the board of one scope
- **GIVEN** more tasks in one scope than one part holds, and tasks elsewhere
- **WHEN** an agent reads all parts of the board of that scope
- **THEN** it gets every task of the scope once, and none of the others
