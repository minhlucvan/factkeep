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

#### Scenario: Without the right
- **WHEN** somebody who may not read the file asks for its cells or finds words from it
- **THEN** they get what they would get for a file that is not there

### Requirement: What is not shown is named
If a part of a file cannot be shown, the app MUST say which, before a person is asked for a yes.

#### Scenario: A chart and a comment
- **WHEN** a workbook has a chart and comments that are not shown
- **THEN** the app names both and offers the download

#### Scenario: Too large, locked or damaged
- **WHEN** a file is too large, has a password or is damaged
- **THEN** the app says which of them it is, offers the download, and other people notice nothing

### Requirement: A person sees what changed
For a new version the app SHALL mark what is different from the approved one.

#### Scenario: One cell
- **WHEN** an agent changes B7 from 12 to 14
- **THEN** the person sees B7 with 12 and 14, and no other mark
