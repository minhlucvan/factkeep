# Spec Delta

## Purpose

Lets agents and people read an Excel, Word or PowerPoint file place by place and change one part of it, while the real file stays the truth and everything else in it stays as it is.

## ADDED Requirements

### Requirement: A file has a card
The card SHALL say which kind of file it is, name its sheets, headings or slides with counts, and mark macros, outside links and a signature. It SHALL name the parts that may hold words and were not read. A file that cannot be read SHALL still get a card, with the reason.

#### Scenario: The card of a workbook
- **WHEN** a workbook with two sheets, one of them hidden, is read
- **THEN** its card names both sheets in their order, says which is hidden, and counts the filled cells and the formulas of each

#### Scenario: The card of a document
- **WHEN** a document with headings is read
- **THEN** its card lists the headings with their level and place

#### Scenario: The card of a presentation
- **WHEN** a presentation is read
- **THEN** its card lists the slides in the order of the show, each with its title

#### Scenario: Macros, outside links and a signature are marked
- **WHEN** a file holds macros, data from another file, or a signature
- **THEN** the card says so, and nothing is run or opened

#### Scenario: A part is not read
- **WHEN** a file holds a chart
- **THEN** the card names that part as not read

#### Scenario: The file cannot be read
- **WHEN** the bytes are no Office file, or a broken one
- **THEN** the card gives the reason, and what to do next

### Requirement: Every piece of the text has an address
The text SHALL give the pieces of a file in order, each with its place and its words. A piece MUST show what a reader of the file sees there now.

#### Scenario: Cells read as a person sees them
- **WHEN** a sheet has shared words, a number, a date, a time and a true
- **THEN** each reads as words, number, date, time and `TRUE` under its address, also when the workbook counts days from 1904

#### Scenario: A formula shows its kept result
- **WHEN** a cell holds a formula with a kept result and another holds one without
- **THEN** the first shows the formula and the result, and the second says that it is not calculated

#### Scenario: Words that Word split read as one
- **WHEN** Word split a sentence into several runs, and holds words that a tracked change took out
- **THEN** the paragraph reads as one sentence, without the words that were taken out

#### Scenario: Slides read in the order of the show
- **WHEN** the order of the slides differs from the names of their parts
- **THEN** the numbers of the slides follow the show, and notes are marked as notes

### Requirement: Two versions are compared by place
A comparison SHALL say for each place whether it is the same, changed, added or gone. Words that only moved MUST count as the same, with the old and the new place.

#### Scenario: One cell changed
- **WHEN** one cell of a workbook was changed and a formula lost its kept result
- **THEN** only these two places are changed, and all others are the same

#### Scenario: A paragraph was put in
- **WHEN** a new paragraph stands before the others, and one of them has a new number in it
- **THEN** one place is added, one is changed, and the others are the same under their new number

#### Scenario: A sentence was replaced by another
- **WHEN** a paragraph is gone and another one with other words stands in its place
- **THEN** one is gone and one is added

### Requirement: A cell can be set
A cell SHALL take a number, words or nothing, and keep its look. Only the parts that the change needs MUST differ from the old file, and every other part MUST be the same to the byte.

#### Scenario: One number is changed
- **WHEN** `May!B7` is set to 443 in a workbook with a chart and a part that nobody here knows
- **THEN** the cell reads 443 with the same look, and all parts but the sheet and the list of sheets are the same to the byte

#### Scenario: An empty place is filled
- **WHEN** a cell is set that the file does not hold yet, in a row that is there or not
- **THEN** it stands in the right order, with the look of its row or column

#### Scenario: Words and nothing
- **WHEN** one cell is set to words with `<`, `&` and spaces around them, and another to nothing
- **THEN** the first reads exactly these words, and the second is empty and keeps its look

#### Scenario: A day in a cell that shows dates
- **WHEN** a cell that shows dates is set to exactly one real day, such as `2026-05-03`, also in a workbook that counts from 1904
- **THEN** it holds this day as a date, and the answer says so. All other words stay words, also there, and a day before Excel counts reliably is refused

### Requirement: No old result stays after a change
When a cell changes, the kept result of every formula on every sheet SHALL be taken out, and the workbook SHALL ask Excel to calculate when it opens. A workbook without formulas MUST keep its list of sheets as it is.

#### Scenario: A total on another sheet
- **WHEN** a cell is set and a formula on another sheet has a kept result
- **THEN** that formula reads as not calculated, and the answer says how many results were taken out

#### Scenario: There is no formula
- **WHEN** a cell is set in a workbook without formulas
- **THEN** only its sheet differs

### Requirement: Words in a document can be changed
Old words SHALL be replaced by new ones if they are there exactly once, also when Word split them into runs. The new words SHALL have the look of the first old one.

#### Scenario: Split words are replaced
- **WHEN** "40 boxes" is changed to "55 boxes" and Word holds it in three runs
- **THEN** the paragraph reads with the new words, in the look of the first run, and only that part of the file differs

#### Scenario: The words are not there once
- **WHEN** the old words are not there, or are there twice
- **THEN** the change is refused, and the refusal says how often and at which places they are

#### Scenario: A tracked change
- **WHEN** the change comes with an author and a date
- **THEN** the old words stand as taken out and the new ones as put in, both under that author and date, and the text reads the new words

### Requirement: Words on a slide can be changed
Old words SHALL be replaced by new ones if they are exactly once on the named slide.

#### Scenario: Only the named slide counts
- **WHEN** the same words are on two slides and the change names one of them
- **THEN** only that slide differs

### Requirement: A change is whole and says what it did
All edits of one call SHALL be done or none. The answer SHALL name each changed place with what it held before and after.

#### Scenario: One of two edits cannot be done
- **WHEN** the second of two edits is refused
- **THEN** no file comes back, and the refusal names the edit and says what to do next

#### Scenario: The answer names the places
- **WHEN** two cells are set
- **THEN** the answer has both places, each with what it held before and after

### Requirement: What is not understood is not changed
A change SHALL be refused, with the reason and the next step, if it would touch something that this reader does not fully understand or that would no longer hold.

#### Scenario: Signed, locked and old files
- **WHEN** a file is signed, needs a password, or is an old `.xls`, `.doc` or `.ppt`
- **THEN** a change is refused, and the refusal says which of these it is

#### Scenario: A cell that belongs to something larger
- **WHEN** a cell is part of a merged area, a formula, the result of an array formula, the heading of a table or a pivot table, or its sheet is protected
- **THEN** setting it is refused with that reason

#### Scenario: Words that are more than words
- **WHEN** the old words stand in a field, a content control, a text box or another person's tracked change
- **THEN** the change is refused with that reason

### Requirement: A hostile file does no harm
The size, the number of parts, the compression and the depth SHALL have hard limits, checked before memory is used. The reader MUST NOT panic, run macros, follow links or read entities of its own from the file.

#### Scenario: The file would unpack to too much
- **WHEN** a file says that it unpacks to more than the limit, or unpacks to more than it says
- **THEN** it is refused before the memory is used

#### Scenario: Names that deceive
- **WHEN** two parts have the same name, or a name leads out of the package
- **THEN** the file is refused

#### Scenario: Deep or foreign XML
- **WHEN** a part is nested too deep, or brings a document type or its own entities
- **THEN** the file is refused

#### Scenario: Broken bytes
- **WHEN** any byte of a file is changed or the file is cut anywhere
- **THEN** reading and changing give an answer or a refusal, and never a panic

#### Scenario: Macros stay as they are
- **WHEN** a cell is set in a workbook with macros
- **THEN** the macros are the same to the byte

#### Scenario: A small file that needs much memory
- **WHEN** a file of a few kilobytes has one long text that thousands of cells share, or an endless row of empty paragraphs
- **THEN** it is refused before the memory is used, and the refusal says that it can still be stored whole

#### Scenario: A small file with very many things
- **WHEN** a file names 100,000 sheets, slides, headers, names or open fields
- **THEN** it is read or refused within two seconds

#### Scenario: Too many edits at once
- **WHEN** one change has more than 200 edits
- **THEN** it is refused before the file is opened

### Requirement: One large file at a time
A file that needs much memory SHALL wait until no other such file is read or changed. A small file MUST NOT wait for it, and only a few small ones SHALL be worked on at one time. Nobody SHALL wait longer than some seconds.

#### Scenario: A small file beside a large one
- **WHEN** a large file is being read and somebody reads a small one
- **THEN** the small one is read at once

#### Scenario: Two large files
- **WHEN** two large files are read at the same moment
- **THEN** one is read after the other, and both are read right

#### Scenario: Nobody waits for ever
- **WHEN** a file waited ten seconds for its turn, or too many wait already
- **THEN** it is refused, and the refusal says that others are being worked on and to try again

#### Scenario: Many small files at once
- **WHEN** four small files are being read and a fifth one comes
- **THEN** it waits for its turn

### Requirement: Every word can be looked over
A program that looks for keys SHALL get every text of a file, also of comments, charts, notes, hidden parts, words that a tracked change took out, and files inside of the file. A part that cannot be looked into MUST be named, so that the file can be held back with this reason. Words that Office split MUST come in one piece, and the cells of a row in one line.

#### Scenario: A key in a comment
- **WHEN** a comment holds a key that Office split into two runs
- **THEN** the key is found, although the text of the file does not have it

#### Scenario: A key with a look in the middle
- **WHEN** a key is split over two runs, and between its halves stands a look, the end of a page, a text box or words that a tracked change took out
- **THEN** the key is found, and two paragraphs, two rows or two lines are still not one word

#### Scenario: A key in a chart
- **WHEN** the title of a chart, or the workbook inside of it, holds a key
- **THEN** the key is found

#### Scenario: A password beside its name
- **WHEN** one cell says `Password` and the next one holds it
- **THEN** both come in one line

#### Scenario: A part that nobody can look into
- **WHEN** a file holds macros or an embedded thing of another program
- **THEN** that part is named, and pictures and fonts are not

#### Scenario: A key between the words
- **WHEN** a key stands in a comment of the XML, in an instruction, in a name, or in the remark of the package
- **THEN** the key is found

#### Scenario: A part in UTF-16
- **WHEN** a part is written in UTF-16, with or without its mark, and a key in it is split over two runs
- **THEN** the key is found

#### Scenario: A part that is no good XML
- **WHEN** a part holds text that cannot be read as XML
- **THEN** the text is looked over as it stands, and the part is named, because split words could not be joined

#### Scenario: A text with the name of a picture
- **WHEN** a text is called `image1.png`
- **THEN** it is looked over like any other text
