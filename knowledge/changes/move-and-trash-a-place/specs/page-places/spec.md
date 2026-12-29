# Spec Delta

## Purpose

People put a page or a whole folder in another place or into the trash with one action, and take it back with one.

## ADDED Requirements

### Requirement: A place moves as a whole
The server SHALL move a page or a folder with all pages below it, and with the comments, decisions and views of each, in one commit. No page MUST get a new version by it, and an older address MUST still lead to the page. The rights to move are those of every other move.

#### Scenario: A folder moves and comes back
- **GIVEN** a folder with an approved page, a comment on it, and a page further below
- **WHEN** a person who may approve moves the folder to another place, and then moves it back
- **THEN** each page stands at its new address with the same version, its yes and its comment, and after the second move all of it is as before

#### Scenario: Something stands there already
- **GIVEN** a folder, and another place with a page in it
- **WHEN** a person moves the folder to the address of that place
- **THEN** nothing moves, and the answer says that something stands there

#### Scenario: Someone may not move what was approved
- **GIVEN** a folder with an approved page
- **WHEN** a person who may write but not approve moves the folder
- **THEN** nothing moves

### Requirement: What names a place is not lost
A folder that a person keeps at the side SHALL follow the folder. The answer to a move SHALL name the open tasks that belong at the old address, the mandates that work for one of the pages now and did not before, and those that worked for one and do not now. A move MUST NOT change what a mandate covers.

#### Scenario: A folder at the side moves
- **GIVEN** a folder that a person keeps among the favourites
- **WHEN** another person moves it
- **THEN** the favourites lead to its new address

#### Scenario: What names the old place is told
- **GIVEN** a folder with an open task that belongs in it, a mandate for it, and another mandate for the place where it goes
- **WHEN** a person moves the folder there, and then back
- **THEN** the answer names the task, the mandate that works there now and the one that does not any more, the way back names the two the other way round, and both mandates cover what they covered

#### Scenario: Someone writes into it meanwhile
- **GIVEN** a folder that a person moves
- **WHEN** another person writes new pages into it at the same moment
- **THEN** all pages that were there move, and each new one went along or stands where it was written

#### Scenario: Pages that are files outside
- **GIVEN** a place whose pages are the files of a folder outside
- **WHEN** a person moves the whole place out of its part of that folder, and then a folder in it to another address in the same part
- **THEN** the first is refused with the place that is possible, and nothing moved, and the second names the files, which move too when the folder is next in step

### Requirement: The places of Factkeep stay
The server MUST NOT move `handbook`, `policies`, `mandates`, `types` or `agents` as a whole, put one of them into the trash, or move something to one of these addresses.

#### Scenario: A place that Factkeep works by
- **GIVEN** a person who may approve
- **WHEN** they move one of these places or put it into the trash
- **THEN** nothing changes, and the answer names the place and says what to do

### Requirement: A place goes to the trash as a whole
The server SHALL put all pages at and below an address into the trash in one commit, and SHALL take exactly the pages out again that it is given, in one commit. It MUST NOT delete a version. A page that was in the trash before MUST stay there.

#### Scenario: A folder goes to the trash and comes back
- **GIVEN** a folder without a page of its own, with two pages, and a third that is in the trash
- **WHEN** a person puts the folder into the trash, and takes the pages back that the answer named
- **THEN** the two are in the trash and then out of it, each with one more version each time, and the third stays in the trash

#### Scenario: One page changed meanwhile
- **GIVEN** a folder that a person put into the trash, and one of its pages that someone took out since
- **WHEN** the person takes all of them back
- **THEN** none of the others comes back, and the answer names the page that changed

#### Scenario: Another space has the same address
- **GIVEN** two spaces with a folder of the same address
- **WHEN** a person of the first puts it into the trash
- **THEN** nothing changes in the second

#### Scenario: One page in it is locked
- **GIVEN** a folder with two pages, one of them locked by the task of an agent
- **WHEN** a person puts the folder into the trash
- **THEN** both stay, and the refusal is the same as for that one page

#### Scenario: An agent throws away what people approved
- **GIVEN** folders with an approved page, an approved policy and an approved mandate
- **WHEN** an agent puts them into the trash
- **THEN** the folder with the mandate is refused as a whole, and with the others it gets the same as with each page alone: the policy holds in the approved version until a person says yes
