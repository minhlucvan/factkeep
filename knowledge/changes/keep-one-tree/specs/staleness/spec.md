# Spec Delta

## MODIFIED Requirements

### Requirement: A fact is stale when its source has moved
A fact SHALL be stale when an item that it rests on now has another version, is missing or is in the trash. The id in the link SHALL say which item is meant. Another address alone, of the item or of a folder above it, MUST NOT make it stale. Other facts MUST NOT be marked.

#### Scenario: The folder of a source moves
- **GIVEN** `report`, which rests on `prices/milk`
- **WHEN** `prices` moves to `costs`, and a new `prices/milk` is made
- **THEN** `report` is not stale. It gets stale when `costs/milk` changes, and not when the new page does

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

#### Scenario: A source has another address
- **GIVEN** `pace` rests on version 2 of `spend`, and `old` on version 1
- **WHEN** `spend` gets the address `costs/spend`, and later version 3
- **THEN** first only `old` is stale, and then `pace` too

#### Scenario: A new fact has the address of the source
- **GIVEN** the same facts, and a new `spend` after the move
- **WHEN** the new `spend` changes
- **THEN** neither `pace` nor `old` is touched by it

#### Scenario: The folder of a source goes into the trash
- **GIVEN** `pace`, which rests on `prices/milk`
- **WHEN** `prices` goes into the trash and comes back
- **THEN** `pace` is stale in between, and sound afterwards
