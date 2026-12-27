# Spec Delta

## MODIFIED Requirements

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
- **GIVEN** an agent that holds a task, or a page in HTML, or a table
- **WHEN** the agent names version 3, and the newest is 4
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
- **THEN** it becomes a suggestion that waits for a yes, and after the yes the page still says which file it is

#### Scenario: An edit is outside of what the agent may change
- **WHEN** an agent edits a page outside of the scope of its task, or that another task has locked, or without the right to write
- **THEN** nothing is written, with the same refusal as for a whole page

#### Scenario: A page in the trash is edited
- **WHEN** someone edits a page that is in the trash
- **THEN** nothing is written, and the refusal says how to bring the page back

## ADDED Requirements

### Requirement: Different blocks are both saved
If someone saves a page in Markdown that has a newer version than the one they read, the server SHALL join both changes block by block. Blocks that only one of them changed MUST have that change. If both changed the same block in different ways, nothing is written and the answer has the block as it was, as theirs and as the other one's. What a held task hands in is never joined.

#### Scenario: Two change different paragraphs
- **GIVEN** a page at version 3, which two people or agents have read
- **WHEN** both save it, each with another paragraph changed
- **THEN** version 5 has both changes, every other byte is the same, and the second answer says that it was joined

#### Scenario: Two change the same paragraph
- **WHEN** both change the same paragraph in different ways
- **THEN** the second save writes nothing, and its answer has the paragraph before, both new ones, and the newest version
- **AND** saved again with that newest version and the chosen words, it is written

#### Scenario: Whole texts, parts and edits
- **WHEN** the same change is saved as a whole text, as parts from an editor, and as old and new words
- **THEN** the page has the same bytes each time

#### Scenario: Someone hands in the result of a task
- **WHEN** an agent hands in a page for its task, and the page has a newer version than the one it read
- **THEN** nothing is joined or written, and the answer names the newest version

### Requirement: Agents suggest on approved pages
If a page in Markdown has an approved version and the writer may not approve, a save SHALL be kept as a suggestion of that writer, and the page MUST stay as it is. Each writer has at most one open suggestion for a page, and saves again into it. The program that keeps the folder of a page in step writes the page as before.

#### Scenario: An agent changes an approved page
- **WHEN** an agent saves a change to an approved page, with or without a task
- **THEN** the page, its yes and what readers and searches get stay the same
- **AND** the answer says that it is a suggestion, and a person finds it under what waits for them

#### Scenario: An agent goes around the suggestion
- **WHEN** an agent writes a new version of an approved page in Markdown, or a suggestion, as a plain fact through the store or the tool `write`
- **THEN** nothing is written, and the refusal says how to suggest it

#### Scenario: The agent goes on
- **GIVEN** an open suggestion of an agent
- **WHEN** it saves again, and names the version of its suggestion that it read
- **THEN** the suggestion gets one more version, and the one before stays

#### Scenario: A person says yes
- **GIVEN** a suggestion, and the page as the person saw both together
- **WHEN** the person says yes
- **THEN** the page gets a new version with these words, approved in the same commit, which names the agent and the suggestion

#### Scenario: The page moved under the suggestion
- **GIVEN** a suggestion that a person looks at
- **WHEN** the page changes before they say yes
- **THEN** nothing is written, and the person sees it joined with the newest page, or both words where they meet

#### Scenario: A person says no
- **WHEN** a person refuses a suggestion with a reason
- **THEN** the page stays, the suggestion stays in the history, and the agent finds the reason

#### Scenario: Two agents suggest
- **WHEN** two agents save changes to the same approved page
- **THEN** there are two suggestions, and neither sees its words changed by the other
