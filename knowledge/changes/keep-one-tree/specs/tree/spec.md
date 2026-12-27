# Spec Delta

## ADDED Requirements

### Requirement: Everything stands in one tree
Each page, file, folder and shortcut SHALL be an item with a permanent id. An entry SHALL say below which item it stands and under which name. An item MAY have content and items below it at once. Entries MUST only be added.

#### Scenario: A page holds pages
- **GIVEN** a page `plan` and a page `plan/costs`
- **WHEN** `plan` moves to `archive/plan`
- **THEN** both stand below `archive`, each has the id, the versions and the comments that it had, and one entry was added

#### Scenario: A folder begins with its first page
- **WHEN** someone writes `teas/green` where no `teas` was
- **THEN** the folder `teas` has an id. If it gets words of its own later, it keeps this id

### Requirement: A move is one entry
A move SHALL add one entry for the item that moves, however much stands below it, and no version. All of it MUST count at once. An item MUST NOT come to stand below itself, and two items at one place MUST NOT have the same name.

#### Scenario: A folder with 10,000 pages moves
- **WHEN** a person moves a folder with 10,000 pages, over a server
- **THEN** one commit has one entry, no reader sees the folder half moved, and every page is read at its new address

#### Scenario: Two moves would make a circle
- **GIVEN** the folders `a` and `b`
- **WHEN** one person moves `a` into `b` and another moves `b` into `a` at the same moment
- **THEN** one of them succeeds, the other is refused with the reason, and both folders can be reached

#### Scenario: Two items trade their names
- **WHEN** one commit moves `a` to `b` and `b` to `a`
- **THEN** both stand there, each with its own id and comments

#### Scenario: One commit moves and writes
- **WHEN** one commit moves `teas` to `drinks` and writes a new `teas/list` and a new `drinks/red`
- **THEN** `drinks/red` stands in the folder that moved, and `teas/list` in a new one

#### Scenario: An address below gets too long
- **WHEN** a move would give a page below an address of more than 500 characters
- **THEN** it is refused, the message names that page, and nothing moved

### Requirement: A write knows where it goes
A write SHALL be able to name an item and a commit, and MUST be refused if this item or one above it has another entry since that commit.

#### Scenario: A folder moves while someone writes
- **GIVEN** an agent that may write in `drafts`, and a place where it may not
- **WHEN** `drafts` moves to that place after the rights of the agent were checked and before its page is stored
- **THEN** nothing is stored, and the rules of the new place decide about a second try

#### Scenario: A folder moves while someone says yes
- **GIVEN** a person who reads a page in `drafts`
- **WHEN** `drafts` becomes a part of the handbook just before the yes arrives
- **THEN** the yes is refused, and the person is told where the page stands now

### Requirement: Trash is a place in time
Putting an item into the trash SHALL add one entry and no version. Everything below it SHALL be in the trash with it. Its name SHALL be free for others. Bringing it back SHALL need one entry.

#### Scenario: A folder goes to the trash and comes back
- **GIVEN** a folder with an approved page and a comment
- **WHEN** a person puts it into the trash and brings it back
- **THEN** no list showed it in between, and the page has its yes and its comment

#### Scenario: Its name was taken
- **WHEN** someone brings back `teas`, and a new `teas` stands there, or the folder above it is in the trash
- **THEN** nothing is changed, and the message asks for another place

#### Scenario: A page went before its folder
- **GIVEN** a page in the trash, and its folder that went there later
- **WHEN** the folder comes back
- **THEN** the page is still in the trash

### Requirement: An agent does not throw away what a person approved
If an agent puts an approved item into the trash, or a folder with one below it, this SHALL wait for the yes of a person, and what was approved SHALL stand and work until then. An agent MUST NOT bring back something that has a yes.

#### Scenario: An agent puts approved pages into the trash
- **GIVEN** a folder with an approved page, and one without
- **WHEN** an agent puts both into the trash
- **THEN** the second is there. The first stands as before, and Today asks a person. Their yes puts it into the trash, and their no leaves it

#### Scenario: An agent brings an approved page back
- **WHEN** a person put an approved page into the trash, and an agent brings it back
- **THEN** it is refused, says that a person can do it, and the page stays in the trash

### Requirement: A shortcut points to an item
A shortcut SHALL hold the id of an item that is no shortcut. Whether an item is a shortcut MUST NOT change. It MUST NOT give a right, and no address, list or copy MUST lead through it.

#### Scenario: A shortcut to a folder above it
- **GIVEN** a shortcut in `teas/green` to `teas`
- **WHEN** someone lists or copies all below `teas`
- **THEN** the shortcut is there once, and nothing below it is followed

#### Scenario: The item moves or goes away
- **WHEN** the item of a shortcut moves, and later goes into the trash
- **THEN** the shortcut leads to its new address, and then says that it is in the trash

#### Scenario: Someone writes through a shortcut
- **GIVEN** an agent that may write in `desk`, with a shortcut there to a folder where it may not
- **WHEN** it writes to an address that goes through the shortcut
- **THEN** it is refused, and nothing is stored in either place
