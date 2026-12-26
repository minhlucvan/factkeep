# Spec Delta

## ADDED Requirements

### Requirement: The folder says where the work belongs
A pull SHALL say in `TASK.md` which scope the task has and what may be written there. The pages that apply SHALL be in one file, from the workspace down, each with its key, its version and whether it is approved. What a page says MUST NOT look like a part of the task.

#### Scenario: An agent reads its scope
- **GIVEN** a task with a scope and two pages that apply
- **WHEN** its agent pulls it
- **THEN** `TASK.md` names the scope and the file, and the file holds both pages in order

#### Scenario: A page pretends to be the task
- **GIVEN** a page whose text has headings like those of `TASK.md` and of the file itself
- **WHEN** a task in its scope is pulled
- **THEN** a reader still sees where each page begins and ends

#### Scenario: A result lies outside
- **GIVEN** a pulled task with the scope `prices`
- **WHEN** its agent puts an output for `reports/may` in the folder and pushes
- **THEN** the push is refused as over any other way, and the file stays
