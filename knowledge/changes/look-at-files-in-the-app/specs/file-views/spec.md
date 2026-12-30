# Spec Delta

## ADDED Requirements

### Requirement: A file opens where it lies
The app SHALL show what stands in an Excel, Word, PowerPoint or PDF file to everybody who may read it, and MUST leave the file as it is.

#### Scenario: Excel
- **WHEN** a person opens a workbook with two sheets
- **THEN** they see the cells of the first one with their addresses, and can go to the second

#### Scenario: Word
- **WHEN** a person opens a Word file
- **THEN** they see its headings, words and tables in order, and that this is a simple view

#### Scenario: PDF
- **WHEN** a person opens a PDF of three pages
- **THEN** they can read all three, and nothing in it runs or calls an address

#### Scenario: Plain text
- **WHEN** a person opens a text whose new version has another line
- **THEN** they see its lines as they stand, never as HTML, and only that line has a mark

#### Scenario: CSV
- **WHEN** a person opens a CSV with commas, semicolons or tabs between its cells, and with lines in quotes
- **THEN** they see a table as that of a workbook, with the cells that changed, and of a long one how much of it is shown

#### Scenario: A web page that somebody put in
- **WHEN** a person opens an HTML file
- **THEN** it stands in the closed frame without scripts, below a line that says who put it in, and never in the app itself

#### Scenario: Without the right
- **WHEN** somebody who may not read the file asks for its cells or finds words from it
- **THEN** they get what they would get for a file that is not there

### Requirement: Search finds the words of a file
A search SHALL find a page by the words of its Excel, Word, PowerPoint and text files, and say where they stand. It MUST show them only to whoever may read the page, and no other page may wait for them.

#### Scenario: Words in a file
- **WHEN** somebody looks for words that stand in one row of a workbook
- **THEN** they find its page, with that row and its place, and the place opens the file there

#### Scenario: The file changed or went away
- **WHEN** a page gets another file, or goes to the trash
- **THEN** nobody finds it by the words of the old file

#### Scenario: Words that nobody can find
- **WHEN** a file is a PDF, cannot be opened, or has more words than a search keeps
- **THEN** the app can say that a search does not find all of its words

### Requirement: What is not shown is named
If a part of a file cannot be shown, the app MUST say which, before a person is asked for a yes.

#### Scenario: A chart and a comment
- **WHEN** a workbook has a chart and comments that are not shown
- **THEN** the app names both and offers the download

#### Scenario: Hidden, or never calculated
- **WHEN** a workbook has a hidden sheet and a formula without a result
- **THEN** the sheet is there with a sign that Excel hides it, and the formula is there with a sign that it has no result

#### Scenario: Tracked changes
- **WHEN** a Word file has words that a tracked change took out
- **THEN** the app says that it has tracked changes which are not shown

#### Scenario: Too large, locked or damaged
- **WHEN** a file is too large, has a password or is damaged
- **THEN** the app says which of them it is, offers the download, and other people notice nothing

#### Scenario: Nothing to show
- **WHEN** a file of which the app can show nothing waits for a yes, such as a ZIP
- **THEN** the app says beside the yes that this file cannot be shown here

### Requirement: A person sees what changed
For a new version the app SHALL mark what is different from the approved one.

#### Scenario: One cell
- **WHEN** an agent changes B7 from 12 to 14
- **THEN** the person sees B7 with 12 and 14, and no other mark

#### Scenario: Something without a mark
- **WHEN** a new version has another chart, lost its chart, or only made a word bold
- **THEN** the app names that this changed, and names nothing that is the same

#### Scenario: Something that only moved
- **WHEN** paragraphs, slides, comments or links changed places, or a chart shows other rows, and no mark shows it
- **THEN** the app says that something else in the file changed

#### Scenario: Only saved anew
- **WHEN** Office saved a file again and only its own notes changed, such as the time, the packing or the numbers of parts
- **THEN** the app says that it was saved again without a change that a person can see

#### Scenario: Nothing to compare with
- **WHEN** the older file cannot be opened, or that version did not have it
- **THEN** the app does not say that nothing else changed

#### Scenario: Something that nobody knows
- **WHEN** a part changed and nobody can say what it is
- **THEN** the app says that something else in the file changed
