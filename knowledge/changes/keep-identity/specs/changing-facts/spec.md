# Spec Delta

## MODIFIED Requirements

### Requirement: Moving keeps every link
Moving a fact SHALL give it the new key in one commit, with all its versions, and MUST NOT write any fact that rests on it. A move MUST NOT make a sound fact stale, and MUST NOT make a stale fact look sound.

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

## REMOVED Requirements

### Requirement: A move sees every fact
**Reason**: A move wrote every fact that rests on the moved one, so it had to read all of them. Now it writes none of them, and a damaged fact elsewhere cannot be harmed by it.
**Migration**: Nothing to do. A damaged fact is still named by every command that reads it.
