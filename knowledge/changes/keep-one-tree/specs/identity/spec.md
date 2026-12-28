# Spec Delta

## MODIFIED Requirements

### Requirement: Every fact has an id
A store SHALL give each item an id with its first entry, and MUST give the same one with every later version, wherever the item moves. No other item of the store MUST ever have it, and it MUST NOT look like a key. An id SHALL be worked out from the first commit and the first address, so it MUST name its item or nothing. Facts, and places that had only something below them, SHALL have one without a new version. An id gives no right.

#### Scenario: A fact changes and moves
- **GIVEN** a fact `plan` with three versions
- **WHEN** it moves to `archive/plan` and gets a fourth
- **THEN** all four versions have one id, and no other fact has it

#### Scenario: The first commit gets one more fact
- **GIVEN** a vault with 500 notes in its first commit, and a comment on one of them
- **WHEN** a setting makes one more of these notes a fact
- **THEN** the comment stands with the same page, and no other id has changed

#### Scenario: A copy works its ids out
- **GIVEN** a copy of a scope, in Git or in SQLite, with pages that moved, left and came back
- **WHEN** someone works out an id from the first commit of a fact in this copy, its date and its address there
- **THEN** it is the id that the copy gives, and reading by it gives that fact

#### Scenario: A page is read by its id
- **WHEN** someone reads `sys/ids/` and the id, in small letters, before the page moved and after
- **THEN** both give the page at its address of that time, no list names this key, and writing to it is refused

#### Scenario: An id comes from somewhere else
- **WHEN** someone reads an id of another account, an id that is made up, or one from before a server went back to a backup
- **THEN** each gives nothing, in the same words

#### Scenario: Facts were written before ids existed
- **GIVEN** a store that an earlier program wrote
- **WHEN** someone reads its facts twice
- **THEN** each has an id, the same both times, and the store has no new commit and no new version

### Requirement: An old address leads on
A read of an address SHALL give the item that stands at exactly this address. If there is none, it SHALL give the one that stood at exactly this address last, with everything above it at that time. A write to an address that was left MUST be refused, with the new one. A page MAY go back to an address of its own.

#### Scenario: Someone opens an old address
- **GIVEN** a page that moved twice
- **WHEN** someone reads its first address
- **THEN** they get the page with its key of now

#### Scenario: A page above has moved
- **GIVEN** `teas/green`, whose page above, `teas`, became `drinks`, and a new page `teas/list`
- **WHEN** someone reads `teas/green`
- **THEN** they get the page at `drinks/green`, although there is a `teas` again

#### Scenario: A slow save meets a page that moved
- **GIVEN** someone who makes a new page in `teas`
- **WHEN** `teas` becomes `drinks` before they save `teas/red`
- **THEN** nothing is stored, no `teas` comes back, and the message names `drinks/red`

#### Scenario: An agent saves to an old address
- **GIVEN** an agent that read `plan` before it moved into the handbook
- **WHEN** it writes to `plan`
- **THEN** nothing is written, the message names the new address, and the rules of that place decide about a second try

#### Scenario: A page goes back
- **WHEN** a page moves from `plan` to `archive/plan` and back
- **THEN** it stands at `plan` with all its versions, and `archive/plan` leads there

### Requirement: An address is not given away in silence
A new item at an address that another one left SHALL be refused, unless its author says that this is meant. A page that exists MAY move there. A link SHALL hold the id of the item that it means. A link that names an address and a version without an id MUST be refused if two items had this version there.

#### Scenario: A new page takes the address
- **GIVEN** `plan` moved away at version 5, and `report` rests on its version 3
- **WHEN** someone writes a new `plan`, and then again with the word that this is meant
- **THEN** the first is refused and names the page that was there. The second is stored, and `report` still rests on the page that moved

#### Scenario: A link could mean two pages
- **GIVEN** two pages that both had version 3 at `plan`
- **WHEN** someone writes a fact that rests on `plan` at version 3, first without an id and then with one
- **THEN** the first is refused and names both, and the second is stored

#### Scenario: A version that nobody wrote there
- **GIVEN** the page moved away at version 5 and is at version 8 now
- **WHEN** a fact names `plan` at version 8, and a new page stands there later
- **THEN** the link counts as missing before and after, until `plan` has a version 8 of its own, and never means the page that moved

#### Scenario: Another page wants the address
- **GIVEN** a `report` that rests on the page that left `plan`
- **WHEN** someone moves an existing page to `plan`
- **THEN** it stands there with its own id, versions and yes, and `report` still rests on the page that left

### Requirement: Nobody moves around a rule
A move SHALL need the right to work at both places. If the item has power before or after the move, or something below it has, it SHALL need the right to approve. A yes MUST NOT stop a move in an ordinary place, and stays. Nothing SHALL move out of its space, or into or out of `sys`.

#### Scenario: An agent takes a rule away
- **WHEN** an agent moves a page out of the handbook, a page with a tip below it, or a page into the seat of another agent
- **THEN** each is refused, says that a person can do it, and nothing moved. The same holds over the command line, MCP and the calls of a store

#### Scenario: An agent moves an approved page
- **GIVEN** an approved `prices` in an ordinary place
- **WHEN** an agent moves it to `old/prices` and writes a new `prices`
- **THEN** `old/prices` is approved, and `prices` waits, says that an approved page stood there, and leads to it

#### Scenario: A page would leave its space
- **WHEN** someone moves a page of one space with the address of another
- **THEN** it is refused as an address that is not there, and nothing says whether the other space has it

## REMOVED Requirements

### Requirement: A page names the ones before it
**Reason**: a link holds the id of its item, so nothing has to be looked up by the pages that stood there before.
**Migration**: read the item by the id in the link.
