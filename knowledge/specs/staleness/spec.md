# staleness Specification

## Purpose

Which facts can no longer be relied on because something beneath them moved. An agent uses this to avoid repeating yesterday's conclusion from today's numbers.

## Requirements

### Requirement: A fact is stale when its source has moved
A fact SHALL be stale when something it rests on now has another version or is missing. Other facts MUST NOT be marked.

#### Scenario: Nothing has changed
- **GIVEN** `pace` rests on version 2 of `spend`, which is the latest
- **WHEN** stale facts are listed
- **THEN** the list is empty

#### Scenario: A source gets a new version
- **GIVEN** `pace` rests on version 2 of `spend`
- **WHEN** `spend` moves to version 3
- **THEN** `pace` is stale, and facts that do not rest on `spend` are not

#### Scenario: A source is missing
- **GIVEN** `pace` rests on `spend`
- **WHEN** no fact named `spend` exists
- **THEN** `pace` is stale

### Requirement: Staleness travels upward
A fact SHALL be stale when something it rests on is stale, through any number of steps.

#### Scenario: The change reaches facts further up
- **GIVEN** `report` rests on `alert`, `alert` on `pace`, and `pace` on version 2 of `spend`
- **WHEN** `spend` moves to version 3
- **THEN** `pace`, `alert` and `report` are all stale

#### Scenario: Facts rest on each other
- **GIVEN** `a` and `b` rest on each other, and `a` also rests on `spend`
- **WHEN** `spend` moves
- **THEN** both are stale and the search ends
