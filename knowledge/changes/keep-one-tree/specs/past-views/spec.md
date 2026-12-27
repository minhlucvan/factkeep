# Spec Delta

## MODIFIED Requirements

### Requirement: A view does not tell of a later move
A "public by" view SHALL show an item under the key that it and the pages above it gave it at that date. What was recorded later SHALL count from its first entry. The view MUST NOT name a later key, and a read of a later key MUST give nothing. If two items have one key by that, only the one that was there first SHALL be shown.

#### Scenario: A page above it moved after the date
- **GIVEN** `bets/tea`, public and recorded in March, whose page above, `bets`, became `failed` in July
- **WHEN** someone asks what was public by June, for the list and for both addresses
- **THEN** `bets/tea` is there, `failed/tea` gives nothing, and nothing says that a page moved

#### Scenario: A fact moved after the date
- **GIVEN** `bets/tea`, public and recorded in March, that moved to `failed/tea` in July
- **WHEN** someone asks what was public by June, for the list and for both keys
- **THEN** it stands there as `bets/tea`, `failed/tea` gives nothing, and no part of the answer has the word `failed`

#### Scenario: A fact was recorded and moved after it was public
- **GIVEN** a price public in April, recorded in December and moved in January
- **WHEN** someone asks what was public by June
- **THEN** it is there under the key that it had in December

#### Scenario: A conclusion rests on a fact that moved
- **GIVEN** `alert` rests on `pace`, which moved, and whose address a new fact has
- **WHEN** someone asks for a view before and after the move
- **THEN** `alert` is there whenever the version of `pace` that it used is, and the new fact changes nothing about it

#### Scenario: Two facts would have one key
- **GIVEN** `plan`, recorded in March and moved to `archive/plan` in July, and a new `plan` recorded in August that was public in April
- **WHEN** someone asks what was public by June
- **THEN** `plan` is the one from March. The new one is left out, with all that rests on it, because two facts cannot have one key and a missing fact does less harm than a wrong one
