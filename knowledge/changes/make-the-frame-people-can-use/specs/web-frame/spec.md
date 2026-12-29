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

### Requirement: Several pages at hand
The web app SHALL keep several pages open as tabs of its own, and SHALL show them only when there is more than one. They MUST be there after a reload of the same tab of the browser, and MUST NOT be kept anywhere else.

#### Scenario: Several pages stay open
- **GIVEN** a page that is read
- **WHEN** a person presses a link with ⌘ or Ctrl, or chooses "Open in a new tab"
- **THEN** that page stands in a tab beside it, and the page that is read stays

#### Scenario: A tab closes
- **GIVEN** two open tabs
- **WHEN** a person closes the one that is read
- **THEN** the other one is read, and the row of tabs is gone

#### Scenario: The tabs are there after a reload
- **GIVEN** two open tabs
- **WHEN** the page is loaded again
- **THEN** both are there, with the same one in front

### Requirement: Find does things too
The box to find SHALL show the last pages and what one can do before a word is typed. It MUST NOT offer what the role of this person never allows.

#### Scenario: Recent pages
- **GIVEN** a person who read three pages
- **WHEN** they open the box to find
- **THEN** it lists them, the last one first, without the page that is read now

#### Scenario: Find does things too
- **GIVEN** a person who may write
- **WHEN** they type the first letters of "settings"
- **THEN** the settings stand below the pages that have the word

### Requirement: Bringing in people, agents and tools
The web app SHALL have one window to invite a person or an agent, and SHALL show each plugin as a card that says what it may read, who used it and where it runs.

#### Scenario: Invite in one window
- **GIVEN** a space with several logins
- **WHEN** a person copies the line for a computer or for an agent that they already have
- **THEN** the line names this space

#### Scenario: Plugins as cards
- **GIVEN** a plugin of which a newer version waits for a yes
- **WHEN** a person looks at the plugins
- **THEN** its card says what it does and that it is connected, and its page says that a version waits
