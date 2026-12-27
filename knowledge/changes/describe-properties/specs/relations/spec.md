# Spec Delta

## ADDED Requirements

### Requirement: A relation stands on one page
A property that links to pages SHALL be stored on the page that has it, and on no other. The page at the other end SHALL show who links to it, under the name that the collection gives, worked out and not stored.

#### Scenario: A person looks from the other side
- **GIVEN** three pages whose grower is Ana, and the name "Varieties" for the other side
- **WHEN** a person opens the page of Ana
- **THEN** the three stand there under "Varieties", and the page of Ana has no new version

#### Scenario: Something is hidden
- **GIVEN** a page in the trash and a page of another space that both name Ana
- **WHEN** a person opens the page of Ana
- **THEN** neither is in the list, and no number tells of them

### Requirement: An edit says which page it changes
A change of a relation from the other side SHALL say before the save which page it changes, and whether that page loses its yes by it.

#### Scenario: A person adds a page from the other side
- **GIVEN** an approved page of a variety without a grower
- **WHEN** a person adds it on the page of Ana
- **THEN** they are told first that the page of the variety changes and waits for a new yes. After that only this page has a new version

#### Scenario: The other page changed meanwhile
- **WHEN** someone else changed the page of the variety after the person saw it
- **THEN** the change is joined if it touches another part, or both are shown, and nothing is lost
