# Spec Delta

## ADDED Requirements

### Requirement: A page in the trash is in no list
A page whose newest version says that it is in the trash MUST NOT be in a list, a search, a check or a folder of keys that someone reads. Whoever names it SHALL still read it with all its versions, and getting everything SHALL give it too. A past view SHALL show it as it was then.

#### Scenario: A page is in the trash
- **GIVEN** two pages, and one of them was moved to the trash
- **WHEN** someone lists, searches, checks and reads the folder, and then names the page
- **THEN** only the last answer has it, and a new version without the mark brings it back everywhere

### Requirement: Whoever moves a page to the trash is seen
Today and the journal SHALL say that a page was moved to the trash. If a person approved the page, this SHALL wait for a yes, and what was approved SHALL work until then. If a person agrees, no older version MUST work in its place.

#### Scenario: An approved page goes to the trash
- **GIVEN** an approved page, and another one that nobody approved
- **WHEN** an agent moves both to the trash, also as part of a task
- **THEN** the first waits for a yes, the second does not, and the journal has both as moved to the trash
