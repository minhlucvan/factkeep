# Spec Delta

## ADDED Requirements

### Requirement: The app shows where work belongs
The board SHALL name the scope of each task that has one, and SHALL let a person choose one scope with all below it. The page of a task SHALL name its scope and, in their order, the pages that applied at its last claim, each with its version and whether it was approved at that time.

#### Scenario: Someone looks at one scope
- **GIVEN** tasks for `prices`, `prices/energy` and `prices-old`, and one without a scope
- **WHEN** a person chooses `prices` on the board
- **THEN** they see the first two with their scopes, also after more tasks load, and the address leads others to the same choice

#### Scenario: A person looks up the rules of a task
- **GIVEN** a task that was claimed when the page of the workspace was approved and that of its scope was only proposed
- **WHEN** a person approves the second page, and then opens the task
- **THEN** it names both in order with their versions, the second as not approved at the claim, and each leads to that version

#### Scenario: Nobody has claimed it yet
- **WHEN** a person opens a task with a scope that was never claimed
- **THEN** it names the scope, and says that the claim fixes the pages

### Requirement: A person gives a task its place
The form for new tasks SHALL take a scope. Asking for a task again SHALL keep its scope, unless the person changes it.

#### Scenario: A task with a scope is asked for again
- **GIVEN** a finished task with the scope `prices`
- **WHEN** a person asks for it again and changes nothing
- **THEN** the new task has the scope `prices`

#### Scenario: A scope is not allowed
- **WHEN** a person asks for a task with the scope `sys/reviews`
- **THEN** the page shows the reason, no task is made, and every typed word stays
