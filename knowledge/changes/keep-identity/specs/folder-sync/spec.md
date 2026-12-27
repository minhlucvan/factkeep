# Spec Delta

## ADDED Requirements

### Requirement: A renamed file is the same page
If exactly one file is gone and exactly one new path has the bytes that both sides had last, a round SHALL move the page. In every other case it MUST do what it does for a file that is gone and one that is new. A rename SHALL count in the limits for many changes.

#### Scenario: A person renames a file
- **GIVEN** a page with comments and a yes that is also a file
- **WHEN** a person moves the file to another folder of the same part
- **THEN** the page has the new address with its versions, comments and yes, and the history says that it came from the folder

#### Scenario: The file was renamed and changed
- **WHEN** a file has another path and other bytes
- **THEN** the old page goes to the trash and there is a new one, and the round says that it could not tell

#### Scenario: A file is moved among the rules
- **GIVEN** a file with a yes outside the handbook
- **WHEN** a person moves it into the part that goes to the handbook
- **THEN** the page moves, waits for a new yes, and no agent works by it before

#### Scenario: The program is killed during a rename
- **WHEN** a round is killed at any call of a move, and another one runs
- **THEN** there is one page and one file, and both sides are the same

### Requirement: A page that moves takes its file along
If a page that is also a file moves inside its part, its file SHALL move on that computer and keep its name and its bytes. It MUST NOT write over a file. A move out of the part MUST be refused, and so MUST one of a file that agents take as an order.

#### Scenario: A person moves such a page
- **WHEN** a person moves a page to another place of the same part
- **THEN** the page says before that a file moves too. After the next round the file is in the new folder with the same bytes

#### Scenario: A file is in the way
- **WHEN** a file that no page has lies at the new path
- **THEN** neither file is touched, and the round names both

#### Scenario: The page would leave its part
- **WHEN** a person moves the page to a place that the folder does not bring in
- **THEN** it is refused, and the message says which places are possible
