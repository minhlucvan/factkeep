# Spec Delta

## ADDED Requirements

### Requirement: A version can say how it was made
A version SHALL be able to say how it was made: by a formula, a query, a script or a step of a playbook, each with its exact version or words. It is what the writer said, and MUST NOT be used as proof. Reading it MUST NOT run anything.

#### Scenario: Each kind comes back
- **WHEN** four versions are written, one for each kind
- **THEN** every store gives each recipe back exactly, and a version without one has none

#### Scenario: A step of a playbook makes a page
- **WHEN** an agent hands in the result of a step
- **THEN** the version names the playbook with its version, the step and the run, and the agent wrote none of it

### Requirement: A recipe adds no version by itself
A write that repeats the latest fact SHALL add no version, whatever its recipe says, and the first recipe stays.

#### Scenario: A query runs again with the same result
- **GIVEN** `pace` rests on `spend`, which a query made
- **WHEN** the query runs a day later and gives the same value
- **THEN** `spend` has no new version, and `pace` is not stale

#### Scenario: The script has a newer version
- **GIVEN** a page made by version 2 of a script that is a fact
- **WHEN** the script gets version 3
- **THEN** the page is not stale, and says that a newer script exists

### Requirement: A recipe gives nothing away
A recipe SHALL have at most 4,000 characters. One that holds what looks like a key or a login MUST be refused, without repeating it. A past view MUST NOT name something in a recipe that the view does not show.

#### Scenario: A query holds a password
- **WHEN** a tool hands in a query with a login in its address
- **THEN** nothing is written, the message says which field, and the login is in no message, log or fact

#### Scenario: The script became public later
- **GIVEN** a value public in March, made by a script that became public in May
- **WHEN** someone asks what was public by April
- **THEN** the value is there, and its recipe says that it was made by a script and not by which

### Requirement: The yes tells the recipe
A page that asks for a yes SHALL say beside it how the version was made, because its text does not show it.

#### Scenario: A page was made by a query
- **WHEN** a person opens a page that waits and was made by a query
- **THEN** the kind, the words of the query and its date stand beside the yes, as text
