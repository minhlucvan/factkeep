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
