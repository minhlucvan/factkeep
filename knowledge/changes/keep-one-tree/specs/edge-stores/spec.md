# Spec Delta

## MODIFIED Requirements

### Requirement: A copy takes moves along
A copy SHALL have the ids of its ledger, so that a decision, its seal and a link mean the same there. It SHALL follow each entry in the scope, into it and out of it, in one commit, and MUST NOT write a version for it. It SHALL follow the names of the pages above the scope, and nothing else of them. A view of the edge as of any date SHALL give the same pages in the scope as the ledger. What left the scope MUST NOT be shown in it after that, and nothing at the edge SHALL say where it went. Only a store that is empty MUST take ids from outside.

#### Scenario: A page with others below it moves within the scope
- **WHEN** a page with 1,000 below it moves at the ledger, and the copy goes on
- **THEN** the edge has one entry more, and every page with its yes at the new address

#### Scenario: A page with others below it comes in, leaves and comes back
- **WHEN** such a page comes into the scope, changes outside after it left, and comes back
- **THEN** a copy that went on each time equals one that is begun anew, except for what it has of the time outside

#### Scenario: A page above the scope gets another name
- **WHEN** `teams` becomes `groups`, and the copy is one of `teams/sales`
- **THEN** the pages stand below `groups/sales` at the edge, and it knows nothing else about `groups`

#### Scenario: Someone brings ids of their own
- **WHEN** a program writes a page with an id of its choice into a store that is no copy
- **THEN** it is refused, and nothing is stored

#### Scenario: A page moves within the scope
- **GIVEN** an edge of `shop`, and a page there with a comment and a yes
- **WHEN** it moves to `shop/archive`, a new page takes its address, and the copy goes on
- **THEN** both pages have the same versions, links and decisions at the edge as at the ledger, and a link by the old key leads to the same page

#### Scenario: A page leaves the scope
- **GIVEN** an edge with `shop/spend`, on which `shop/pace` rests
- **WHEN** `shop/spend` moves to `power/spend`, changes there, and the copy goes on
- **THEN** no question at the edge gives the page, and a view of before still does
- **AND** `shop/pace` names its source as not here, and neither the new address nor the change can be found in any file of the edge

#### Scenario: A page comes into the scope
- **GIVEN** an edge of `shop`, and a page `power/price` with three versions and a yes, which moves to `shop/price`
- **WHEN** the copy goes on
- **THEN** the page is there with all three versions, their writers and the yes. They have the date of the move, because it was not in the scope before

#### Scenario: A page leaves and comes back
- **WHEN** a page leaves the scope, changes elsewhere and comes back
- **THEN** the edge has every version of it once, with its number

#### Scenario: The copy stops while a page comes in
- **WHEN** the copy is stopped at any commit, also between two versions of a page that comes in, and goes on
- **THEN** the edge is the same as one that was copied without a stop

#### Scenario: An edge is begun after the moves
- **WHEN** someone begins a new edge after pages moved in and out
- **THEN** it is the same as one that was copied before and after each move
- **AND** before the first yes, the command says how many pages come along that left the scope since

#### Scenario: A number does not fit
- **GIVEN** a page outside the scope that was new at an address which another page had left
- **WHEN** it comes into the scope and the copy goes on
- **THEN** it is there with its versions from 1, because a number belongs to an item and not to an address
