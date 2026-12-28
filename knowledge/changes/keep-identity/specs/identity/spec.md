# Spec Delta

## ADDED Requirements

### Requirement: Every fact has an id
A store SHALL give each fact an id with its first recorded version, and MUST give the same one with every later version, wherever the fact moves. No other fact of the store MUST ever have it, and it MUST NOT look like a key. It SHALL be worked out from the first commit, its date and the first address, in the same way by every store, so it names its fact or nothing. Facts that were there before SHALL have one without a new version. An id gives no right.

#### Scenario: A fact changes and moves
- **GIVEN** a fact `plan` with three versions
- **WHEN** it moves to `archive/plan` and gets a fourth
- **THEN** all four versions have one id, and no other fact has it

#### Scenario: Facts were written before ids existed
- **GIVEN** a store that an earlier program wrote
- **WHEN** someone reads its facts twice
- **THEN** each has an id, the same both times, and the store has no new commit and no new version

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

### Requirement: A move changes the address and nothing else
A move SHALL be one commit that says where a fact stands from then on. It MUST NOT add a version if the fact is the same, and MUST NOT change one. The author SHALL name the version they saw and the address where they saw it.

#### Scenario: A page moves
- **GIVEN** `plan` at version 3
- **WHEN** someone moves it to `archive/plan`
- **THEN** it stands there at version 3, a list shows only the new address, and its versions, dates and writers are as before

#### Scenario: Two people move one page
- **GIVEN** two people who both saw `plan` at version 3
- **WHEN** one moves it to `archive/plan` and the other to `old/plan`
- **THEN** the second is refused and told where it stands, and the page has one address

#### Scenario: A page is changed and moved at once
- **WHEN** one commit moves a page and gives it other words
- **THEN** it stands at the new address with one more version

#### Scenario: Something stands there
- **WHEN** someone moves a page to an address with a page, or two pages to one address in one commit
- **THEN** it is refused, the message names the address, and nothing moved

#### Scenario: A place moves with all that is in it
- **GIVEN** a place with 10,000 pages and their comments
- **WHEN** a person moves the place
- **THEN** one commit moves all of them, and a watcher that asks what changed hears of each once

### Requirement: An old address leads on
A read of an address that a page left SHALL give the page at its address of now. A write to it MUST be refused, with the new address. A page MAY go back to an address of its own.

#### Scenario: Someone opens an old address
- **GIVEN** a page that moved twice
- **WHEN** someone reads its first address
- **THEN** they get the page with its key of now

#### Scenario: An agent saves to an old address
- **GIVEN** an agent that read `plan` before it moved into the handbook
- **WHEN** it writes to `plan`
- **THEN** nothing is written, the message names the new address, and the rules of that place decide about a second try

#### Scenario: A page goes back
- **WHEN** a page moves from `plan` to `archive/plan` and back
- **THEN** it stands at `plan` with all its versions, and `archive/plan` leads there

### Requirement: An address is not given away in silence
A new fact at an address that another one left SHALL be refused, unless its author says that this is meant. Its versions MUST then start above the last one that stood there, so that a key and a version name one fact for ever. A fact that exists MUST NOT move to such an address.

#### Scenario: A new page takes the address
- **GIVEN** `plan` moved away at version 5, and `report` rests on its version 5
- **WHEN** someone writes a new `plan`, and then again with the word that this is meant
- **THEN** the first is refused and names the page that was there. The second makes a page whose first version is 6, and `report` still rests on the page that moved

#### Scenario: A version that nobody wrote there
- **GIVEN** the page moved away at version 5 and is at version 8 now
- **WHEN** a fact names `plan` at version 8, and a new page stands there later
- **THEN** the link counts as missing before and after, until `plan` has a version 8 of its own, and never means the page that moved

#### Scenario: Another page wants the address
- **WHEN** someone moves an existing page to `plan`
- **THEN** it is refused, and the message says to write a new page there

### Requirement: A page names the ones before it
A record SHALL name each other fact that stood at one of its addresses, with its id and its last version there, so that an older link finds it. A view of the past MUST name only what was there by its date. Reading a fact by such an id MUST pass the same check as any other read.

#### Scenario: An address was given away twice
- **GIVEN** one page left `plan` at version 5, a second one at version 7, and a third stands there
- **WHEN** someone reads `plan`
- **THEN** the third names the first with 5 and the second with 7, and every store names the same for the same log

#### Scenario: The old page moved again
- **GIVEN** `report` rests on `plan` at version 3, that page moved twice, and `plan` has a new page
- **WHEN** someone follows the link
- **THEN** they get the page that moved, at its address of now

#### Scenario: A view of before
- **GIVEN** a page that left `plan` in July, where a new one stands since August
- **WHEN** someone reads as of June or as of July, or asks what was public by then
- **THEN** nothing names a page or a move that came later

#### Scenario: Someone may not read the page before
- **GIVEN** a page before this one, moved to a place that a member may not see
- **WHEN** the member reads it by its id
- **THEN** they get nothing, in the words for an id that does not exist

### Requirement: What belongs to a page goes with it
A move by a command, the app or an agent SHALL move the comments and decisions of a page in the same commit. A page that a task holds MUST NOT move. What a task takes in, and the place of its result, SHALL lead on.

#### Scenario: A page with comments moves
- **GIVEN** a page with an open comment, a settled one and two decisions
- **WHEN** it moves
- **THEN** all four stand with it, the open comment is about the same words of the same version, and nothing is left at the old address

#### Scenario: A task holds the page
- **WHEN** someone moves a page that an agent is working on
- **THEN** it is refused, and the message names the task

#### Scenario: A result comes back after the move
- **GIVEN** a task whose result shall go to a page that moved since
- **WHEN** a person says yes to the result
- **THEN** it becomes the next version of that page at its address of now. If this lies in a place with power, the page says so before the yes

### Requirement: Links in words lead on
A link in the text or in a property of a page SHALL lead to a page that moved, and the text MUST stay as it is. If the address was given away, the page SHALL say that two pages are meant, and MUST NOT choose one.

#### Scenario: A link names a page that moved
- **GIVEN** an approved page with `[[people/ana]]`, in its text and in a property
- **WHEN** that page moves to `former/ana`
- **THEN** both links lead there, and the page with the links has no new version and keeps its yes

#### Scenario: The address has a new page
- **GIVEN** the same page, and a new page at `people/ana`
- **WHEN** a person looks at the link
- **THEN** it says that there are two, and names both with their addresses

### Requirement: What a person keeps stays with the page
A page that a person keeps at the side SHALL stay the same page after a move, and MUST NOT become another one that takes its address. A folder that is moved as a whole SHALL keep its place there too. This gives no right to see anything.

#### Scenario: A favourite moves
- **GIVEN** a person who keeps `plan` at the side
- **WHEN** it moves to `archive/plan`, and a new page takes `plan`
- **THEN** the list shows `archive/plan` in the same place and not the new page, and taking it away or keeping the new one works for each alone

#### Scenario: A favourite was kept before ids existed
- **GIVEN** a favourite that an earlier program stored by its address
- **WHEN** the server starts with this program, and the page moves later
- **THEN** the favourite shows the page at its address of now

#### Scenario: The server stops while a folder moves
- **GIVEN** a person who keeps a folder at the side
- **WHEN** the server stops after the folder moved and before the list says so
- **THEN** the folder is missing from the list until the person keeps it again, and every page and every other favourite is right

#### Scenario: A page was looked at before it moved
- **GIVEN** a person who has seen all of `plan`
- **WHEN** it moves without a change, and a new page takes `plan`
- **THEN** the page that moved is not shown as changed for them, and the new page is shown as new

#### Scenario: A favourite moves out of sight
- **WHEN** a kept page moves to a place that this person may not see
- **THEN** the list leaves it out, and says nothing about where it went

### Requirement: Nobody moves around a rule
A move SHALL need the right to write at both addresses. An agent MUST NOT move a page that has a yes or that lies in a place with power. Nothing SHALL move out of its space, or into or out of `sys`.

#### Scenario: An agent takes a rule away
- **WHEN** an agent moves a page out of the handbook, a page with a yes, or a page into the seat of another agent
- **THEN** each is refused, says that a person can do it, and nothing moved. The same holds over the command line, MCP and the calls of a store

#### Scenario: A page would leave its space
- **WHEN** someone moves a page of one space with the address of another
- **THEN** it is refused as an address that is not there, and nothing says whether the other space has it
