# Spec Delta

## MODIFIED Requirements

### Requirement: Moving keeps every link
Moving a page SHALL give it and all below it the new key in one commit and one entry, with all its versions, and MUST NOT write any fact that rests on it. A move MUST NOT make a sound fact stale, and MUST NOT make a stale fact look sound. A dry run SHALL say what moves, which pages need a new yes, and who may write there after it.

#### Scenario: A page moves by command with all below it
- **GIVEN** a page with others below it that rest on each other and on others
- **WHEN** a person runs the command first as a dry run and then for real
- **THEN** the dry run changed nothing and named what the real one did, and nothing is stale because of it

#### Scenario: A fact with facts above it is moved
- **GIVEN** `alert` rests on `pace`, which rests on `spend`, and a person approved `alert`
- **WHEN** someone moves `spend` to `costs/spend`
- **THEN** one commit holds the change, `pace` and `alert` have no new version, no fact is stale, and `alert` is still approved

#### Scenario: A stale fact rests on the moved one
- **GIVEN** `pace` rests on version 1 of `spend`, now at version 2
- **WHEN** someone moves `spend`
- **THEN** `pace` is still stale, and the result names it

#### Scenario: The new key is taken
- **WHEN** someone moves a fact to a key that has a fact
- **THEN** it is refused and nothing changes

#### Scenario: A fact was moved by an earlier program
- **GIVEN** a superseded fact whose text says "Moved to `costs/spend`."
- **WHEN** someone reads both keys
- **THEN** both are there as two facts, as before
