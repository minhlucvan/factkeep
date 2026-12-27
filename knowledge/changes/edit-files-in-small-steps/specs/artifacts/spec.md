## ADDED Requirements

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
