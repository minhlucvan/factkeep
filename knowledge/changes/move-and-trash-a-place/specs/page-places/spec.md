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
