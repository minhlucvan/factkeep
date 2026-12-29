# Spec Delta

## Purpose

What stands around every page of the web app: the list at the side, its menus, the settings, and the ways from one place to another.

## ADDED Requirements

### Requirement: One menu for each page and folder
The web app SHALL offer the same menu for a page wherever it stands at the side, with the three dots and with a right click, and SHALL offer it for a folder without a text too. It MUST leave out what this person may not do, and say why. Moving a place and putting it into the trash MUST each have an undo.

#### Scenario: One menu for a page everywhere
- **GIVEN** a page at the side
- **WHEN** a person who may write presses its three dots, or presses it with the right button
- **THEN** the menu has favourites, rename, move to, duplicate, copy link and the trash, in this order

#### Scenario: A folder has the menu too
- **GIVEN** a folder in which pages lie and that has no text of its own
- **WHEN** a person who may write opens its menu
- **THEN** they can rename it, move it and put it into the trash

#### Scenario: Someone who only reads
- **GIVEN** a person who may only read
- **WHEN** they open the menu of a page
- **THEN** it has nothing that the server would refuse, and it says that they can read but not change

#### Scenario: A page moves to another place
- **GIVEN** a page in a folder
- **WHEN** a person chooses "Move to"
- **THEN** they can choose each first place but the one where it is, and never the page itself

### Requirement: Short names with a page of their own
The side list SHALL name Policies, Mandates and Members each as one entry, and each MUST lead to a page of its own.

#### Scenario: Policies and mandates are two places
- **GIVEN** the web app
- **WHEN** a person opens Policies, and then Mandates
- **THEN** each has its own page, and its own row at the side is marked
