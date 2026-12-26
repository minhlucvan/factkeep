# vault-store Specification

## Purpose

How a folder of Markdown notes inside a Git repository serves as a store, and what the store never touches in it.

## Requirements

### Requirement: A note with a known status is a fact
The store SHALL treat a note as a fact only if its front matter has a status that Factkeep knows or that the folder's settings translate. Every other file is a page and SHALL NOT appear as a fact.

#### Scenario: A handwritten note is read
- **GIVEN** a note with a status, a title and no other field
- **WHEN** someone reads it
- **THEN** its value is the title, its kind is asserted and its text is everything after the front matter

#### Scenario: A folder uses its own words
- **GIVEN** settings that translate a status, a kind and the names of fields, and an offset from UTC
- **WHEN** someone reads a note that uses them
- **THEN** they get the translated status, kind, evidence and dates, and a day counts from its end in that offset

#### Scenario: A period is given in days
- **GIVEN** a note with a first and a last day of validity
- **WHEN** someone reads it, or the store writes the same period
- **THEN** it lasts from the start of the first day to the end of the last, in the folder's offset, and both are written as days

#### Scenario: The settings have a mistake
- **WHEN** the settings hold a name the store does not know
- **THEN** opening the store is refused and the message names the file

#### Scenario: A field cannot be read
- **GIVEN** a fact whose date is not a date
- **WHEN** someone reads it
- **THEN** they are told the file, the line and the fix, and get no fact with the date left out

### Requirement: A note's place is its key
The store SHALL derive a key from the note's path, or use the key the note names. It MUST NOT choose between two notes with one key.

#### Scenario: A name has spaces, accents or quotes
- **WHEN** notes have spaces, accents, quotes or line breaks in their names
- **THEN** each has a valid key, and its history is read correctly

#### Scenario: A note names its own key
- **GIVEN** a note that names a key
- **WHEN** the note is moved to another folder
- **THEN** it keeps its key and its version

#### Scenario: Two notes have one key
- **WHEN** someone reads a key that two notes share
- **THEN** it is refused, and both files are named

### Requirement: Nothing else is touched
A commit SHALL contain only the notes it writes, and SHALL change only the fields that differ. If it fails, the notes and what was staged MUST be as they were before.

#### Scenario: Other work is waiting
- **GIVEN** other files that are staged, edited or new
- **WHEN** an agent commits a fact
- **THEN** the commit holds only that fact, and the other files are staged, edited or new as before

#### Scenario: A commit hook refuses
- **GIVEN** a hook that refuses every commit, and other work that is waiting
- **WHEN** an agent commits a new fact and a changed one
- **THEN** it gets the hook's reason, and every file and everything staged is as before

#### Scenario: One field changes
- **GIVEN** a note with comments, fields of its own and Windows line endings
- **WHEN** an agent changes its status
- **THEN** only the status line differs

#### Scenario: A note has uncommitted edits
- **WHEN** an agent writes to a note that a person has edited and not committed
- **THEN** it is refused, told to commit the edit first, and the edit stays

#### Scenario: A page is in the way
- **WHEN** an agent writes a new fact where a page already is
- **THEN** it is refused and the page is unchanged

#### Scenario: A symbolic link leads elsewhere
- **WHEN** a note or a folder is a symbolic link
- **THEN** the store neither reads nor writes through it

#### Scenario: Git would store something else
- **WHEN** Git is set to change a note's content as it stores it
- **THEN** the commit is refused before it is made, and the files are as before

#### Scenario: Git checked the notes out with Windows line endings
- **GIVEN** Git set to turn line endings into Windows ones on disk only
- **WHEN** an agent reads a note and changes it
- **THEN** the text is as Git recorded it, the file keeps its Windows line endings, and Git sees no other change

#### Scenario: The repository is in the middle of something
- **WHEN** a merge is unfinished or no branch is checked out
- **THEN** a commit is refused with what to do first, and reading still works

### Requirement: History is what Git recorded
The commits of the store SHALL be those on the current branch's main line that touch the folder, counted from 1. Their dates MUST NOT go back.

#### Scenario: A branch is merged
- **GIVEN** a note changed twice on a branch
- **WHEN** the branch is merged
- **THEN** the merge is one commit and the note gets one new version

#### Scenario: Git holds dates out of order
- **GIVEN** a commit dated earlier than the one before it
- **WHEN** someone reads as of a date between the two
- **THEN** the later commit does not appear

#### Scenario: The clock is between two seconds
- **WHEN** an agent commits at half past a second
- **THEN** the commit is recorded at the next whole second

#### Scenario: The folder is part of a larger repository
- **WHEN** commits touch only files outside the folder
- **THEN** they are not counted, and no file outside the folder is read as a note

#### Scenario: The repository has no commits
- **WHEN** someone opens it, reads it and commits a fact
- **THEN** it is empty at first, and the fact is in commit 1

#### Scenario: There is no usable repository
- **WHEN** the folder is in no repository, in a bare one, or in a copy with its history cut
- **THEN** opening it is refused with the command that fixes it

### Requirement: Edits count before they are committed
The latest view SHALL include edits that are not committed, as part of the commit that will follow. A view of the past MUST NOT include them.

#### Scenario: A note is edited by hand
- **WHEN** a person edits a note and does not commit it
- **THEN** the latest view shows the next version, and views by commit or date show the version before

#### Scenario: A note is deleted and written again
- **WHEN** a person deletes a note, commits, and an agent writes the key again
- **THEN** the key was absent in between, its earlier versions are still readable, and the count goes on

#### Scenario: A source is not committed yet
- **WHEN** an agent commits a fact that rests on an uncommitted edit
- **THEN** it is refused, because that version may still change

### Requirement: A link can be a source
A note SHALL be able to name its sources as links. Each stands for the version its source had when the link was added or when the value of the citing fact last changed. No other edit MUST move it.

#### Scenario: A linked source changes later
- **GIVEN** a note that rests on a link to another note
- **WHEN** the other note changes and the citing one does not
- **THEN** the citing fact still names the older version

#### Scenario: A linked source is not a fact
- **WHEN** a note rests on a link to a page, or to nothing
- **THEN** the source is still named, with version 0, so that it counts as missing

#### Scenario: Only the wording is corrected
- **GIVEN** a note that rests on a link, and whose source has changed since
- **WHEN** someone changes its text, status, dates or evidence, by hand or with the command, in one commit with the source or later
- **THEN** it still names the older version

#### Scenario: The value is worked out again
- **GIVEN** the same note
- **WHEN** someone changes its value in the note
- **THEN** it names the newest version of each source

#### Scenario: Someone looked, and the value is still right
- **GIVEN** the same note
- **WHEN** someone links the source again with the command, or writes its version in the note
- **THEN** it names that version, and later edits keep it

#### Scenario: One more source is linked
- **GIVEN** the same note
- **WHEN** someone adds a link to another source by hand
- **THEN** the new link stands for the newest version, and the one that was there keeps its older version

### Requirement: Several programs can use one folder
The store SHALL stay correct when several programs and people use the repository at once.

#### Scenario: Several programs write at once
- **WHEN** eight separately opened stores each add a version to one fact, trying again when refused
- **THEN** there are eight versions, and none is lost

#### Scenario: Another program commits
- **GIVEN** a store that has already read the folder
- **WHEN** another program commits
- **THEN** the next read shows it

#### Scenario: Git is busy
- **WHEN** another program holds Git's own lock
- **THEN** the store waits briefly, then is refused with the reason, and the files are as before

#### Scenario: A hook reads the store
- **WHEN** a commit hook opens the store and reads it
- **THEN** the hook gets an answer instead of waiting for ever

### Requirement: Mistakes are listed with their fix
The store SHALL list every bad field, shared key and broken link in the notes on disk, with the file, the line and what to do.

#### Scenario: Notes have mistakes
- **GIVEN** a bad date, an unknown status, a shared key and links that lead nowhere
- **WHEN** someone asks for the problems
- **THEN** each is listed with its line and a fix

#### Scenario: Links are fine
- **WHEN** links use a name, a path, a heading, a label or an attachment, or stand inside code
- **THEN** none is listed

### Requirement: Lists are filled in between their marks
The store SHALL fill each marked list with the facts it asks for, and MUST NOT change anything outside the marks or make a commit.

#### Scenario: A list is filled in
- **GIVEN** a note with a marked list for a scope and a status
- **WHEN** the lists are built, and then built again
- **THEN** the list holds a linked row for each such fact, the rest of the note is the same, and the second run changes nothing

#### Scenario: A list is only tried out
- **WHEN** the lists are built as a dry run
- **THEN** the notes that would change are named and none is changed

#### Scenario: A list has no end mark
- **WHEN** a list has a start mark and no end mark
- **THEN** nothing is written, and the file and line are named

### Requirement: Git shows who wrote a version
The names of a writer SHALL be in the message of the Git commit, one to a line. A commit without them SHALL show the name of its Git author as the person, and never the address.

#### Scenario: A person looks with Git
- **WHEN** an agent writes a fact and a person runs `git log`
- **THEN** the message names the agent, and the note itself does not

#### Scenario: A person edits a note by hand
- **WHEN** they commit a changed note with Git
- **THEN** that version shows their Git name as the person

### Requirement: An open store reads only what is new
A store that stays open SHALL read only the commits that came after the last one it has read, whoever made them. Its answers MUST be those of a store that was opened just now. If the history was rewritten, it SHALL read all of it again.

#### Scenario: A long history is not read again
- **GIVEN** an open store that has read its history
- **WHEN** it commits a fact and reads it back
- **THEN** it does not read the old commits again

#### Scenario: People use Git beside an open store
- **GIVEN** a store that stays open
- **WHEN** people commit, amend, reset, merge, switch branches and change the settings, and the store commits in between
- **THEN** after each step it gives the same facts, versions and dates as a store that was opened just now

### Requirement: A write that was cut short is taken back
If a program ends in the middle of a write to a vault, the next one SHALL bring each note that nobody touched since back to its last commit, unless Git had already made the new commit. It MUST NOT change a note that someone edited after that.

#### Scenario: The program is killed while it writes
- **WHEN** the program is killed at any moment of a write, and the vault is used again
- **THEN** the store holds the whole commit or nothing of it, no file of the write is left, and the next write works

#### Scenario: Someone changed a note after the kill
- **GIVEN** a program that was killed in the middle of a write
- **WHEN** a person edits one of its notes before the vault is used again
- **THEN** their edit stays
