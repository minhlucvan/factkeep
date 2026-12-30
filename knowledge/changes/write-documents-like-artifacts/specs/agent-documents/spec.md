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

#### Scenario: What a person changed on a page
- **WHEN** a person wrote another price, took a line out and gave the page a new title
- **THEN** the answer names each line with the old and the new words, and the new title

#### Scenario: A title with a line break
- **WHEN** a title or the name of a file holds a line break, or a letter that turns the text around
- **THEN** a refusal shows it written out on one line, so that no page can write a line of its own there

#### Scenario: What a person changed in an Office file
- **WHEN** a person changed a cell, and a formula has another result because of it
- **THEN** the answer names the cell first and the formula last. In a Word file, a new first paragraph does not make all others look changed

#### Scenario: What a person changed in a folder
- **WHEN** a person changed one file, added one and took one away
- **THEN** the answer names the lines in the first one, and says which file is new and which is gone. A file that cannot be compared is named too

#### Scenario: Only something beside the words changed
- **WHEN** a person gave a workbook another look or another name
- **THEN** the answer says so, and that its words are the same if only the look is another

#### Scenario: Very much was changed
- **WHEN** 100 lines are others
- **THEN** the answer shows 20 changes, says how many more there are, and cuts long lines

### Requirement: No key comes in with a document
A document or an edit in which something looks like a key or a password MUST be refused, whichever way it comes in. The refusal SHALL say where that is, and never what stands there.

#### Scenario: A key in a new document
- **WHEN** an agent puts in a folder with a key in line 3 of `js/app.js`, or a workbook with one in a comment
- **THEN** it is refused with the file, and with the line if it is a text

#### Scenario: A key in an edit
- **WHEN** an edit writes a key into a page, a file of a folder, a cell or a paragraph
- **THEN** it is refused. A key that was there before does not stop an edit of other words
- **AND** a block of a private key with the same first line and another body is another key

#### Scenario: A file that nobody can look into
- **WHEN** a folder has a PDF and a workbook with macros
- **THEN** both are named as files in which nobody can look for keys, and pictures are not

#### Scenario: A person decides about a file that nobody can look into
- **WHEN** a person who may approve opens such a folder
- **THEN** one quiet line right above what the yes means names both files, on the page and in Today, until the yes is given. Whoever may not approve is not asked to look

### Requirement: Office files leave a folder only with a yes that says so
A folder that is kept in step SHALL hold Office files back unless its rule says that they come in, and a person approved that version. One with a key, with macros, or with a part that nobody can look into SHALL stay in the folder under every rule. A page SHALL never write an Office file.

#### Scenario: A rule from before Office files
- **WHEN** a person approved a rule that says nothing of Office files
- **THEN** they stay in the folder, and the rule reads and is written as before, to the byte

#### Scenario: Office files under a rule that says so
- **WHEN** an agent hands in a rule that lets them in, and later a person approves it
- **THEN** nothing comes in before the yes, and after it each file is a page with the same bytes. Under a rule without it again, the files and their pages stay as they are

#### Scenario: A person reads what the yes lets in
- **WHEN** a person opens a rule that lets Office files in
- **THEN** one plain line before the yes says that Excel, Word and PowerPoint files come in too, and that a change in the space never reaches the file

#### Scenario: An Office file that stays in the folder
- **WHEN** a folder with such a rule has a workbook with a key in a comment, one with macros and an old `.xls`
- **THEN** all three stay, each with its reason, and none says what the key is

#### Scenario: A program that is older than the rule
- **WHEN** a program reads an approved rule with a word that it does not know
- **THEN** it does nothing in that folder and says that it has to be updated. It never goes on under an older version of the rule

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

#### Scenario: A PDF or a picture over MCP
- **WHEN** an agent reads a PDF or a picture with the tool `read`, also a PDF whose bytes are good UTF-8
- **THEN** it hears in one sentence what it is, how large it is and how to get it, and gets none of its bytes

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
An address for bytes MUST take one file of the named size for the named document, once, and within ten minutes. What counts MUST be the right at the moment when the bytes come. It MUST go through the same checks as every other way in, and MUST give no right to read.

#### Scenario: A file is sent
- **WHEN** an agent asks over MCP for an address for a PDF and sends the file there
- **THEN** the document has a new version that waits for a yes, and the answer names what nobody can look into

#### Scenario: Used again
- **WHEN** the address is used a second time, too late, or for more bytes
- **THEN** it is refused and nothing is stored

#### Scenario: Two at the same time
- **WHEN** several send a file to the same address at the same time
- **THEN** one of them writes one version, and all others are refused

#### Scenario: Other bytes than announced
- **WHEN** fewer bytes come than were named, more, or none, or the line breaks
- **THEN** nothing is stored, nothing stays on the disk, and the address is used up

#### Scenario: The right is gone
- **WHEN** the key ends, the key that it came from ends, it may only read now, or its agent is out, before the bytes come or while they do
- **THEN** nothing is stored

#### Scenario: The task is gone
- **WHEN** an address was made for a task, and the task was given back or somebody else took it
- **THEN** nothing is stored

#### Scenario: A task that came later
- **WHEN** an agent asks for an address without a task, claims a task, and then sends the file
- **THEN** nothing is stored, and the refusal says to ask again with that task

#### Scenario: A file for keys
- **WHEN** a file has the name of one for keys or logins, and that name is also hidden or not allowed on some computers
- **THEN** it is refused at every door

#### Scenario: The page changed meanwhile
- **WHEN** the page has a newer version, left its address, is locked, or a page stands now where none was
- **THEN** nothing is written over it, and the refusal says why and quotes nothing

#### Scenario: A password in the file
- **WHEN** the file holds something that looks like a password
- **THEN** it is refused, nothing stays on the disk, and the refusal does not repeat it

#### Scenario: The secret goes nowhere else
- **WHEN** an address is open
- **THEN** its secret is in no log, no list, no answer to somebody else, no file of the server and no backup, and it opens nothing else

#### Scenario: A false host
- **WHEN** a request names another host than that of the server
- **THEN** the answer names no host, and only the path

#### Scenario: A name that is a command
- **WHEN** the name of the file holds signs that a shell understands
- **THEN** the command in the answer does not have the name in it
- **AND** a name with a path or a line break is refused

#### Scenario: Too many addresses
- **WHEN** a key has 8 addresses open, or a person has 32 with all their agents
- **THEN** no further one is made
- **AND** asking again for the same document ends the older one of the same running copy, and no other

#### Scenario: Too many uploads
- **WHEN** the server takes as many uploads as it may
- **THEN** the next one is told to try again, and its address still works later

#### Scenario: One person with many uploads
- **WHEN** a person with all their keys, or an agent that belongs to nobody, takes half of the room for uploads
- **THEN** their next one is told to wait, and its address still works later
- **AND** others can still send

### Requirement: A document says what it rests on
Over MCP, a new document without a task SHALL say what it rests on, or that it rests on nothing. The command line and HTTP do not ask for it.

#### Scenario: Nothing is said
- **WHEN** an agent puts in a new report over MCP without a task and names no source
- **THEN** it is refused, and the answer says how to name one or none

#### Scenario: A source that moved
- **WHEN** a source moved, and the push names it by its old address, with or without its version, for a task or not
- **THEN** the document rests on the page at its address of now, and once, also if the task gave the same page
- **AND** if the task gave it, another page stands there now and no version is named, the push is refused and asks which one is meant

### Requirement: A person can put a file in
A person who may write there SHALL be able to put a file in with the browser. The server SHALL name the largest file that it takes, and it MUST be the size at which it refuses.

#### Scenario: Dropped on a page
- **WHEN** a person drops a PDF on a page
- **THEN** it stands below this page with its name and in history under theirs, and the page links to it

#### Scenario: Larger than the server takes
- **WHEN** a program asks who it is, and the server takes files of 1 MB at most
- **THEN** the answer names that size in bytes, and a file with one byte more is refused
