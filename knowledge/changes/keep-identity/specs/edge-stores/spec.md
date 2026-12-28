# Spec Delta

## ADDED Requirements

### Requirement: A copy takes moves along
A copy SHALL move a page at the edge when it moved at the ledger, in one commit, and MUST NOT write a version for it. A view of the edge as of any date SHALL give the same pages in the scope as the ledger. A page that left the scope MUST NOT be shown in the scope after that, and nothing at the edge SHALL say where it went.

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
- **GIVEN** a page that was new at an address outside the scope which another page had left, so that its first version is not 1
- **WHEN** it comes into the scope and the copy goes on
- **THEN** nothing is written, and the message names the page and says to copy a scope that holds both
