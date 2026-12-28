# Spec Delta

## Purpose

What the server may answer from its index, and what happens when the index is behind, damaged or gone, so that nobody ever takes the index for the truth.

## ADDED Requirements

### Requirement: The index can always be made again
Everything in the index SHALL follow from the store alone. An index that was built anew MUST give the same answers in the same order as one that followed every change. Without the file the server SHALL start, and build it.

#### Scenario: Someone deletes the file
- **GIVEN** a space with thousands of pages that were changed, moved, thrown away and brought back in random order
- **WHEN** the server stops, the file is deleted, and the server starts
- **THEN** every list, search, link and stale chain is the same as before, in the same order

#### Scenario: A backup is started
- **WHEN** someone makes a backup and starts a server on it
- **THEN** the backup holds no index, and the lists of the copy are those of the original

### Requirement: The index proves where it stands
The index SHALL keep the commit that it stands at, together with a mark of what the store wrote there. At each opening the server MUST compare both with the store. If they do not fit, it SHALL build the index anew and answer nothing from the old one.

#### Scenario: The facts come from an older backup
- **GIVEN** an index that stands at commit 900
- **WHEN** the facts are replaced by a copy that ends at commit 700, and the server starts
- **THEN** no answer names anything that only the lost commits held

#### Scenario: Another history has as many commits
- **GIVEN** a copy of the facts that went its own way and also has commit 900
- **WHEN** it takes the place of the facts, and the server starts
- **THEN** the answers are those of the copy

#### Scenario: Two spaces are mixed up
- **WHEN** someone copies the index of one space into the folder of another
- **THEN** nothing of the first space is in any answer of the second

### Requirement: A stop in the middle leaves no half
A change and the commit that the index stands at SHALL be saved together or not at all. After the server is killed at any moment, it SHALL go on from the last saved place. While the first building is not done, the index MUST NOT answer.

#### Scenario: The server is killed while it follows
- **WHEN** the server is killed again and again while many people save, and then starts
- **THEN** the answers are those of an index that was built anew

#### Scenario: The server is killed while it builds
- **WHEN** the server is killed halfway through the first building, and starts again
- **THEN** it goes on where it was, and no list comes before all pages are in it

### Requirement: A damaged index hides nothing
If the file is damaged, has a format that this program does not know, or is no index, the server SHALL say so in its log, remove it and build a new one. It SHALL look for damage after each start. The store MUST NOT be touched by this. If the file is a link, only the link is removed.

#### Scenario: Bytes were overwritten
- **GIVEN** an index in which a part was overwritten with noise
- **WHEN** the server starts
- **THEN** the log names the space and the damage, and the lists are right again without anyone doing something

#### Scenario: A newer program was here
- **GIVEN** an index with a higher format
- **WHEN** an older program starts on it
- **THEN** it builds its own, and does not guess what the other one means

### Requirement: The rest works without the index
Opening a page, saving, claiming and deciding SHALL work while the index is built or cannot be written. A read that needs it SHALL wait for at most 2 seconds, and then be refused as `behind`, with how far the building is.

#### Scenario: A large space is built
- **WHEN** someone opens and saves a page, and asks for a list, while the index of a large space is built
- **THEN** the page opens and is saved, and the list comes or says that it is being prepared

#### Scenario: The disk refuses the index
- **WHEN** the file cannot be written
- **THEN** pages can still be read, the log says why, and the server tries again by itself

### Requirement: A read sees what was saved before it
A read from the index SHALL see everything that was stored before it began, also what others saved, and SHALL say at which commit it stands. If a caller names a commit that the store never had, the read MUST be refused.

#### Scenario: Someone reads their own save
- **WHEN** a person saves a property and asks for the table with the commit of their save
- **THEN** the table has the new value

#### Scenario: A program follows without a number
- **WHEN** an agent saves a page, and another program without any number searches right after it
- **THEN** it finds the page by its new words

#### Scenario: A page changes while all are read
- **GIVEN** a space with more pages than are read at once
- **WHEN** someone changes a page while the server reads all of them for the first time
- **THEN** the page is in the first list too

#### Scenario: The store is older than the caller
- **GIVEN** a server that went back to an older backup
- **WHEN** a program names a commit after the end of that store
- **THEN** it is told at once that this commit is not here, and does not wait

### Requirement: A past view never comes from the index
The index knows only the newest state. A read as of a date or public by a date MUST be answered from the store alone. A read that only the index can answer SHALL be refused if it names a date.

#### Scenario: A later fact is in the index
- **GIVEN** a page that was written in July
- **WHEN** someone lists or searches as of June
- **THEN** the page is neither in the answer nor in a number, a link or a hint about it

#### Scenario: Someone asks for the links of June
- **WHEN** someone asks which pages linked here as of June
- **THEN** it is refused, and the refusal says that links are only known for now and how to read a page as of June

### Requirement: Facts that agents find stay the same
What an agent finds over MCP SHALL be the same with the index and without it: the same facts in the same order, each with the same content, reasons and decision, the same number of others, and the same facts that cannot be read. The answer MUST be from one moment. If the index cannot answer, the facts themselves SHALL, and the agent MUST NOT be refused for it.

#### Scenario: Any question is asked twice
- **GIVEN** a space with pages, values, sources, approvals, refusals, moves and trash, in any order
- **WHEN** an agent finds with any words, scope, writer, limit and `after`, once with the index and once without
- **THEN** both answers are the same, letter by letter

#### Scenario: Words that the page search does not know
- **GIVEN** a fact that is no page, with the value `20%`, a field `monthly_cost` and a source `invoice-7.pdf`
- **WHEN** an agent finds `20%`, `y_c`, `7.p` or a single letter in the middle of a word
- **THEN** the fact is found each time

#### Scenario: A source changes, and not the fact
- **GIVEN** a total that rests on a price
- **WHEN** the price changes, and an agent finds the total
- **THEN** the row says that the price moved

#### Scenario: A commit lands during the question
- **WHEN** one commit changes `a` and adds `b` while an agent finds both
- **THEN** the answer holds the old `a` alone, or the new `a` with `b`

#### Scenario: A page goes into the trash and comes back
- **GIVEN** a page with a word that nothing else has
- **WHEN** it goes into the trash, and later comes back
- **THEN** no answer has it or counts it while it is there, and each has it again after that

#### Scenario: A reader may not see a place
- **GIVEN** a reader who may not see a place, with facts there that fit and one that nobody can read
- **WHEN** an agent of theirs finds
- **THEN** no row, no number, no `next` and no list of what cannot be read tells of them

#### Scenario: An agent finds while the index is built
- **GIVEN** a space whose index is not whole yet, or damaged
- **WHEN** an agent finds a fact over MCP
- **THEN** it gets the same answer as always, only later

### Requirement: A no to a change takes no earlier yes away
If a person refuses the newest version of a page, the index SHALL still know that an earlier version was approved, by whom and when, and beside it that the newest one was refused. The map SHALL count the page as approved. Neither the map nor a list MUST show the newest version as approved, or say that it waits for a yes.

#### Scenario: A person refuses a change to an approved page
- **GIVEN** a page that a person approved, with a newer version by an agent
- **WHEN** a person refuses the newer version
- **THEN** the map counts the page as approved and as not waiting, and a rule on it still holds with its approved words

### Requirement: The right to read is checked at each read
A read from the index SHALL be let in by the same check as a read from the store, each time. The index of a space MUST NOT hold anything of another space. What Factkeep keeps for itself, such as a draft that waits for a yes, MUST NOT be in a list, a search, a link or a count. Only a search says beside its pages which results of a work that follows a page have the words, to whoever may read that work.

#### Scenario: Another space uses the same words
- **GIVEN** two spaces with pages of the same title
- **WHEN** someone with a key for one of them searches, lists and follows links
- **THEN** no answer, no count and no "many pages are meant" tells of the other space

#### Scenario: A draft waits
- **GIVEN** a draft that waits for a yes and holds a rare word
- **WHEN** someone searches for that word
- **THEN** nothing is found
