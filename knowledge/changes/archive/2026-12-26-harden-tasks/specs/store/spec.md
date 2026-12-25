# Spec Delta

## MODIFIED Requirements

### Requirement: A store says what changed
A store SHALL give the newest version of each fact that changed after a commit, in the order of the commits, and the commit to ask from next. Nobody who asks again from there SHALL miss a change. A changed fact that cannot be read SHALL be named with the problem, and MUST NOT keep the others from being given.

#### Scenario: Someone asks what changed
- **GIVEN** three commits, of which the last two changed two facts
- **WHEN** someone asks what changed after the first
- **THEN** they get the newest version of each of the two facts once, and asking from the new point gives nothing

#### Scenario: Someone asks in parts
- **GIVEN** many facts from several commits
- **WHEN** someone asks for a few at a time, always from where the last part ended
- **THEN** they get every fact, and no commit is cut in two

#### Scenario: A changed fact cannot be read
- **GIVEN** a store with a readable fact and a damaged one
- **WHEN** someone asks what changed
- **THEN** they get the first, and the name of the second with its problem
