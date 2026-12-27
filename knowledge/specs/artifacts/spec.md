# artifacts Specification

## Purpose

Documents, pages, tables, data, files and folders that agents make from facts, so that a reader can follow any number to its source and learn when it no longer holds.

## Requirements

### Requirement: An artifact is a fact
An artifact SHALL be kept as the value of a fact, in any store, with the same keys, versions and sources. A value that is marked as an artifact and cannot be read as one MUST be refused with the reason.

#### Scenario: Every kind of artifact is read back
- **WHEN** an agent stores a document, a page, a table, data, a file and a folder, and reads them again
- **THEN** each comes back as it was written

#### Scenario: A field of an artifact is misspelled
- **WHEN** an artifact has a field that does not exist, such as `cite`
- **THEN** reading it fails and names the field

#### Scenario: An ordinary fact is not an artifact
- **WHEN** a fact's value is a number, or an object with other names
- **THEN** it is not taken for an artifact, and nothing is refused

### Requirement: A folder can be written on every computer
An artifact MAY be a folder of files, each named by its path, its SHA-256 and its size. A folder with a path that leads out of it, that some computer cannot hold, or that some computer takes for another path in it MUST be refused with the path and the reason.

#### Scenario: A folder holds a path that leads out of it
- **WHEN** a folder names a file `a/../../b`, `/etc/passwd`, `C:/a`, `con` or `.git/config`
- **THEN** reading it fails, names the path and says what to do

#### Scenario: Two paths of a folder differ only in case
- **WHEN** a folder holds `docs/a` and `Docs/b`, or a file `a` and a file `a/b`
- **THEN** reading it fails and names both

### Requirement: An artifact becomes stale like any fact
An artifact SHALL be stale when a fact it rests on has moved, is missing or is stale, by the same rule as every fact.

#### Scenario: The source of a number in an artifact moves
- **GIVEN** a report that rests on version 1 of `spend`
- **WHEN** `spend` gets version 2
- **THEN** the report is stale, and a report that rests on version 2 is not

### Requirement: A place names its exact source
A citation SHALL tie one place in an artifact to the exact version of a fact the artifact rests on. A citation whose place is not in the artifact, or whose fact the artifact does not rest on, MUST be reported.

#### Scenario: A table cell names its source
- **GIVEN** a report that rests on version 2 of `spend/search`
- **WHEN** it cites that fact for the cell in row "Search" and column "Spend"
- **THEN** the cell leads to version 2 of `spend/search`

#### Scenario: A citation leads nowhere
- **WHEN** an artifact cites a fact it does not rest on, and a row that is not in its table
- **THEN** both are reported, each with its place

### Requirement: A place is found again or reported as lost
A place SHALL be found in another version by its exact words, or by its row and column name. If there is no match, or more than one, it MUST be reported as lost and MUST NOT be moved to a similar place.

#### Scenario: The words are still there
- **GIVEN** a comment on a sentence
- **WHEN** paragraphs are added before it
- **THEN** the sentence is found in its new position

#### Scenario: The words have changed
- **WHEN** one word of the sentence is replaced
- **THEN** the place is lost

#### Scenario: The same number stands in two sentences
- **GIVEN** a place on "41,200" in the second of two sentences that hold it
- **WHEN** it is looked up
- **THEN** the second is found, and it is lost once the text beside it changes

#### Scenario: A cell has a new value
- **GIVEN** a place on row "Search" and column "Spend"
- **WHEN** the rows are put in another order and the value changes
- **THEN** the cell is found with its new value

#### Scenario: Two rows have the same name
- **WHEN** a table has two rows named "Search" under one heading
- **THEN** a place on that row is lost, because either could be meant

#### Scenario: Two tables have the same row and column
- **GIVEN** two tables under different headings, each with row "Search" and column "Spend"
- **WHEN** a place names the heading
- **THEN** the cell under that heading is found, and without a heading it is lost

### Requirement: Stored markup is text
HTML inside a document SHALL be read as text. It MUST NOT become markup, and a link MUST lead only to a web address.

#### Scenario: A document holds a script
- **WHEN** a document holds a script tag, an image with an error handler and a link that runs code
- **THEN** the tags are read as plain words and the link has no target

#### Scenario: A document holds words that its reader never sees
- **WHEN** a document holds the title of a link, a link definition, a cell beyond the last column, or a sign such as `&Pay;` that stands for no character
- **THEN** those words can be listed, also when the same words are shown in another place

### Requirement: A chart shows the table above it
A chart in a document SHALL take its labels and numbers from the table before it. If it cannot, its source SHALL be shown as text with the reason.

#### Scenario: A chart names two columns
- **GIVEN** a table of channels and spend, followed by a chart of those columns
- **WHEN** the document is read
- **THEN** the chart holds each row's label and number, and changes when the table does

#### Scenario: A chart names a column that is not there
- **WHEN** a chart asks for a column the table does not have
- **THEN** its text is shown, with the reason

### Requirement: A page changes in small steps
Whoever may change a page in Markdown, a page in HTML or a table SHALL be able to do so with old words and new words. The old words of each edit MUST stand there exactly once, byte for byte, when its turn comes. All edits of one call SHALL be written as one new version, or none of them.

#### Scenario: Several edits go in one call
- **GIVEN** a page at version 3
- **WHEN** an agent names version 3 and gives two edits, and the second one changes words that the first one wrote
- **THEN** version 4 has both, every other byte is the same, and version 3 stays
- **AND** the answer names version 4, and for each edit the line, the old words and the new ones

#### Scenario: One edit does not fit
- **WHEN** the second of three edits names words that are not on the page
- **THEN** nothing is written, and the refusal says that it was edit 2 of 3, why, and what to do

#### Scenario: The old words stand there twice
- **WHEN** the old words of an edit stand on more than one place, also if these places overlap
- **THEN** nothing is written, and the refusal names the lines and asks for more of the words around the right one

#### Scenario: Two edits meet
- **WHEN** the old words of the second edit are there only because the first one wrote them
- **THEN** both are made, one after the other
- **AND** if the first one took them away, the second one is refused and nothing is written

#### Scenario: The words are there in another way
- **WHEN** the old words are not there byte for byte, but are with the line ends of Windows, with other spaces, or with an accent that is written in another way
- **THEN** nothing is written, and the refusal says so and names the line

#### Scenario: An edit says nothing
- **WHEN** an edit has no old words, or its new words are the same as its old ones
- **THEN** nothing is written, and the refusal says which edit it is and what to do

#### Scenario: Someone only looks
- **WHEN** an agent gives edits and asks only to see what they would do
- **THEN** it gets the same answer or the same refusal as otherwise, and nothing is written

#### Scenario: Someone changed the page meanwhile
- **WHEN** an agent names version 3, and the newest is 4
- **THEN** nothing is written, and the answer names version 4, whether or not the old words still stand there

#### Scenario: One cell of a table changes
- **GIVEN** a table with numbers, words and empty cells
- **WHEN** an agent changes one number, as the table stands in CSV
- **THEN** that cell is a number, and every other cell is what it was

#### Scenario: Something without words is edited
- **WHEN** an agent edits a picture, a folder or an Office file
- **THEN** nothing is written, and the refusal says how to hand in a whole new version

### Requirement: An edit has no rules of its own
An edit SHALL go the same way as a page that is handed in whole. Its place, a trial, a draft, the scope and the claim of a task, the trash, the file of a folder and the yes to an approved page MUST count as they do there.

#### Scenario: An agent on trial edits its draft
- **GIVEN** an agent on trial, a task that it holds, and its draft
- **WHEN** it edits the page at the place where the draft should stand
- **THEN** the draft gets a new version, and nothing stands at the place

#### Scenario: A draft that was sent back is edited
- **GIVEN** a draft that a person sent back, and nothing at the place where it should stand
- **WHEN** the agent that holds the task edits the page at that place, with the version of the draft that it read
- **THEN** the draft gets a new version from the text of that draft, and the version that was sent back stays as it was
- **AND** who does not hold the task is refused, and nothing is written

#### Scenario: An approved page is edited
- **WHEN** an agent edits an approved page that came from a folder
- **THEN** the new version waits for a yes, and still says which file it is

#### Scenario: An edit is outside of what the agent may change
- **WHEN** an agent edits a page outside of the scope of its task, or that another task has locked, or without the right to write
- **THEN** nothing is written, with the same refusal as for a whole page

#### Scenario: A page in the trash is edited
- **WHEN** someone edits a page that is in the trash
- **THEN** nothing is written, and the refusal says how to bring the page back

### Requirement: A file says what it is
A file of Excel, Word or PowerPoint and a PDF SHALL have its own type when it is stored and when it is downloaded. It MUST stay a download, and nothing opens it.

#### Scenario: A sheet is stored and downloaded
- **WHEN** an agent stores `may.xlsx`, and a person downloads it in the app
- **THEN** both have the type of an Excel file, and the browser is told to save it and not to guess

#### Scenario: A file has a type that nobody knows
- **WHEN** a file says of itself that it is `text/html`, or something that is not on our list
- **THEN** it is downloaded as plain bytes
