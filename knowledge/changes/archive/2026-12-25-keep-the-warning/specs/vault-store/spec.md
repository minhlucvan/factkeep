# Spec Delta

## MODIFIED Requirements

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
