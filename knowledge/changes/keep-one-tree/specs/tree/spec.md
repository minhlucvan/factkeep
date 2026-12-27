# Spec Delta

## ADDED Requirements

### Requirement: Everything stands in one tree
Each page, file and shortcut SHALL be an item with a permanent id. An entry SHALL say below which item it stands and under which name. There is one kind of page: each MAY have pages below it, and there is no folder beside it. Entries MUST only be added.

#### Scenario: A page holds pages
- **GIVEN** a page `plan` and a page `plan/costs`
- **WHEN** `plan` moves to `archive/plan`
- **THEN** both stand below `archive`, each has the id, the versions and the comments that it had, and one entry was added

#### Scenario: Nobody has written on a page yet
- **GIVEN** `teas/green`, written where no `teas` was
- **WHEN** someone opens `teas`, then gives a right there and makes a shortcut to it, and then writes the first word
- **THEN** it opens as a page with its title and what is below it. The first word gives it version 1, and its id, its place, the right and the shortcut stay

#### Scenario: Someone searches for a page without words
- **GIVEN** `teas/green`, and nobody has written on `teas`
- **WHEN** someone searches for "teas", and then for a word that stands only on `teas/green`
- **THEN** the first search has `teas`, found by its address, and `teas/green`. The second has only `teas/green`

#### Scenario: A set of files is one item
- **GIVEN** an agent with `AGENTS.md` and two more files, and a page `agents/writer/notes`
- **WHEN** someone lists what stands below the agent
- **THEN** they get the page `notes`. The files are the content of the agent, and one version and one yes cover all of them

### Requirement: A move is one entry
A move SHALL add one entry for the item that moves, however much stands below it, and no version. All of it MUST count at once. An item MUST NOT come to stand below itself, and two items at one place MUST NOT have the same name.

#### Scenario: A page with 10,000 below it moves
- **WHEN** a person moves a page with 10,000 below it, over a server
- **THEN** one commit has one entry, no reader sees it half moved, and every page is read at its new address

#### Scenario: Two moves would make a circle
- **GIVEN** the pages `a` and `b`
- **WHEN** one person moves `a` into `b` and another moves `b` into `a` at the same moment
- **THEN** one of them succeeds, the other is refused with the reason, and both can be reached

#### Scenario: Two items trade their names
- **WHEN** one commit moves `a` to `b` and `b` to `a`
- **THEN** both stand there, each with its own id and comments

#### Scenario: One commit moves and writes
- **WHEN** one commit moves `teas` to `drinks` and writes a new `teas/list` and a new `drinks/red`
- **THEN** `drinks/red` stands below the page that moved, and `teas/list` below a new one

#### Scenario: An address below gets too long
- **WHEN** a move would give a page below an address of more than 500 characters
- **THEN** it is refused, the message names that page, and nothing moved

### Requirement: A write knows where it goes
A write SHALL be able to name an item and a commit, and MUST be refused if this item or one above it has another entry since that commit.

#### Scenario: A page above moves while someone writes
- **GIVEN** an agent that may write in `drafts`, and a place where it may not
- **WHEN** `drafts` moves to that place after the rights of the agent were checked and before its page is stored
- **THEN** nothing is stored, and the rules of the new place decide about a second try

#### Scenario: A page above moves while someone says yes
- **GIVEN** a person who reads a page in `drafts`
- **WHEN** `drafts` becomes a part of the handbook just before the yes arrives
- **THEN** the yes is refused, and the person is told where the page stands now

### Requirement: Trash is a place in time
Putting an item into the trash SHALL add one entry and no version. Everything below it SHALL be in the trash with it. Its name SHALL be free for others. Bringing it back SHALL need one entry.

#### Scenario: A page goes to the trash with all below it
- **GIVEN** a page with an approved one below it, and a comment there
- **WHEN** a person puts it into the trash and brings it back
- **THEN** no list showed it in between, and the approved one has its yes and its comment

#### Scenario: Its name was taken
- **WHEN** someone brings back `teas`, and a new `teas` stands there, or the page above it is in the trash
- **THEN** nothing is changed, and the message asks for another place

#### Scenario: A page went before the one above it
- **GIVEN** `teas/green` in the trash, and `teas` that went there later
- **WHEN** `teas` comes back
- **THEN** `teas/green` is still in the trash

### Requirement: An agent does not throw away what a person approved
If an agent puts an approved item into the trash, or one with an approved item below it, this SHALL wait for the yes of a person, and what was approved SHALL stand and work until then. An agent MUST NOT bring back something that has a yes.

#### Scenario: An agent puts approved pages into the trash
- **GIVEN** two pages, one with an approved page below it
- **WHEN** an agent puts both into the trash
- **THEN** the other one is there. The first stands as before, and Today asks a person. Their yes puts it into the trash, and their no leaves it

#### Scenario: An agent brings an approved page back
- **WHEN** a person put an approved page into the trash, and an agent brings it back
- **THEN** it is refused, says that a person can do it, and the page stays in the trash

### Requirement: A shortcut points to an item
A shortcut SHALL hold the id of an item that is no shortcut. Whether an item is a shortcut MUST NOT change. It MUST NOT give a right, and no address, list or copy MUST lead through it.

#### Scenario: A shortcut to a page above it
- **GIVEN** a shortcut in `teas/green` to `teas`
- **WHEN** someone lists or copies all below `teas`
- **THEN** the shortcut is there once, and nothing below it is followed

#### Scenario: The item moves or goes away
- **WHEN** the item of a shortcut moves, and later goes into the trash
- **THEN** the shortcut leads to its new address, and then says that it is in the trash

#### Scenario: Someone writes through a shortcut
- **GIVEN** an agent that may write in `desk`, with a shortcut there to a place where it may not
- **WHEN** it writes to an address that goes through the shortcut
- **THEN** it is refused, and nothing is stored in either place
