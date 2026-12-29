# Spec Delta

## ADDED Requirements

### Requirement: One way for every kind of document
An agent SHALL be able to read, put in and change a document with the same three calls over HTTP, MCP and the command line.

#### Scenario: Words in a page
- **WHEN** an agent sends old words that stand there once, and new ones
- **THEN** there is one new version with only these words changed, and the answer names it and gives the link

#### Scenario: A cell
- **WHEN** an agent sets B7 in a workbook with a chart
- **THEN** B7 has the new value, and every part of the file that has nothing to do with it is the same to the byte

#### Scenario: One file of several
- **WHEN** an agent changes `app.js` in a document of five files
- **THEN** the other four are the same, and there is one new version

#### Scenario: Two edits, and one does not fit
- **WHEN** one of two edits names words that are not there
- **THEN** nothing is written, and the answer names the edit and the nearest place

#### Scenario: Many files in one change
- **WHEN** the files that one change names have more than 64 MB together
- **THEN** none of them is opened, nothing is changed, and the answer says to make several changes

#### Scenario: Notes on two files
- **WHEN** one change sets cells in two workbooks of a folder
- **THEN** each note, such as on formulas without a result, names its file

#### Scenario: A page in JSON
- **WHEN** an agent edits the words of a page in JSON
- **THEN** it is refused, and the answer says that the page can be read in parts, but only be put in again as a whole

### Requirement: Nobody writes over a newer version
A change MUST name the version that was read. If there is a newer one, nothing SHALL be written, and the answer SHALL say what changed since.

#### Scenario: A person was faster
- **WHEN** a person saved version 4 while the agent works on 3
- **THEN** the change of the agent is refused with what differs, and the words of the person stand

### Requirement: Long documents are read in parts
A read SHALL name the parts of a document first, and give a part by its address.

#### Scenario: A large workbook
- **WHEN** an agent reads a workbook with 20,000 rows
- **THEN** it gets a card of at most 2 kB with its sheets, and then the cells it asks for

#### Scenario: One address for reading and changing
- **WHEN** an answer names a cell as `May!B7` or `'May''s sales'!B7`
- **THEN** the same words name that cell in the next read and in the next change

#### Scenario: An address that means nothing
- **WHEN** an agent asks for `B7` without a sheet, for lines 9 to 3, or for a cell that no sheet has
- **THEN** it is refused, and the answer shows how each kind of part is named

#### Scenario: A heading that is there twice
- **WHEN** an agent asks for `# Prices` and two headings have these words
- **THEN** it is refused, and the answer names the lines of each, so that the agent can ask for lines

#### Scenario: Lines behind the end
- **WHEN** an agent asks for lines 380 to 500 of a text with 400 lines, or for lines 500 to 600
- **THEN** it gets lines 380 to 400 with their numbers, and the second is refused with the number of lines

#### Scenario: A page in parts
- **WHEN** an agent reads a page in Markdown without naming a part
- **THEN** it gets the number of lines and each heading, and the words of a heading give what stands under it

#### Scenario: A Word file and a presentation in parts
- **WHEN** an agent reads a Word file or a presentation
- **THEN** the card names its paragraphs and headings, or its slides with their titles, and each piece comes with its address

#### Scenario: A part that is too long for one answer
- **WHEN** an agent asks for lines or cells with more than 60 kB
- **THEN** it gets the first whole ones and the address of the rest, and all answers together leave nothing out
- **AND** if one line, paragraph or cell alone is too long, it is cut and the answer says so

#### Scenario: What cannot be read in parts
- **WHEN** a document is a PDF, a picture, an old Office file or larger than 64 MB
- **THEN** its card says why it cannot be read here, and a change of a part is refused

#### Scenario: Other bytes than the document names
- **WHEN** the bytes of a file are not those that the document names
- **THEN** nothing is read from them, nothing is changed, and the answer says so

### Requirement: An edit says one thing
An edit SHALL either put new words for old ones or set one cell. What a cell cannot take as it is meant MUST be refused.

#### Scenario: An edit that is both or neither
- **WHEN** an edit names a cell and old words, or a cell without a value
- **THEN** it is refused, and the answer says what is missing or too much

#### Scenario: Nothing and no value
- **WHEN** an edit sets a cell to `null`
- **THEN** the cell is emptied, and leaving the value out is refused

#### Scenario: A formula as words
- **WHEN** an edit sets a cell to `=SUM(B2:B11)`
- **THEN** it is refused, because it would stand there as words and count nothing

### Requirement: Bytes come in once and only there
An address for bytes MUST take one file of the named size for the named document, once, and within ten minutes.

#### Scenario: Used again
- **WHEN** the address is used a second time, too late, or for more bytes
- **THEN** it is refused and nothing is stored

### Requirement: A document says what it rests on
A new document without a task SHALL say what it rests on, or that it rests on nothing.

#### Scenario: Nothing is said
- **WHEN** an agent puts in a report and names no source
- **THEN** it is refused, and the answer says how to name one or none

### Requirement: A person can put a file in
A person who may write there SHALL be able to put a file in with the browser.

#### Scenario: Dropped on a page
- **WHEN** a person drops a PDF on a page
- **THEN** it stands below this page with its name and in history under theirs, and the page links to it
