# Spec Delta

## ADDED Requirements

### Requirement: A right holds for a folder and all below
A person who may manage an item SHALL be able to give a person, an agent or a team the right to work, approve or manage there. It SHALL hold for the item and for everything below it. Rights MUST only add to each other and to the role in the space.

#### Scenario: Someone may write in one folder only
- **GIVEN** a member who reads the space, with the right to work in `teas`
- **WHEN** they write `teas/green`, `teas/old/red` and `prices/milk`
- **THEN** the first two are stored and the third is refused. The same holds over the command line, MCP, HTTP and the calls of a store

#### Scenario: A right is taken back
- **WHEN** a person takes the right back
- **THEN** the next write is refused, and the history says who gave it and who took it, and when

### Requirement: Nobody gives more than they have
A right MUST NOT be given by someone who does not have it at that item. An agent MUST NOT get the right to approve or to manage.

#### Scenario: An agent asks for more
- **WHEN** an agent gives itself a right, or a person gives an agent the right to approve
- **THEN** each is refused, and nothing changed

### Requirement: A move tells what it changes
A move SHALL say before it is done who may write there by it, who no longer may, which pages need a new yes, and which pages get another type or lose theirs. It MUST NOT write into a page because of this. An agent MUST NOT make a move that changes who may write.

#### Scenario: A folder would go to other people
- **GIVEN** `teas`, where a member may write, and `archive`, where they may not
- **WHEN** someone asks to move `teas` into `archive`
- **THEN** a dry run names that member. An agent is refused, and a person can do it

#### Scenario: A folder gets another type
- **GIVEN** `teas` with 40 pages, of which 3 name their type themselves, in a folder that says that its pages are products
- **WHEN** someone asks to move `teas` into a folder that says that its pages are events
- **THEN** a dry run says that 37 pages become events. After the move no page has a new version, each value is as it was written, and each yes stays

#### Scenario: A right goes with its folder
- **GIVEN** a right on `teas`
- **WHEN** `teas` moves, and a new `teas` is made
- **THEN** the right holds in the folder that moved, and not in the new one
