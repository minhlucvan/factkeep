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

### Requirement: A relation can say what it leads to
A relation SHALL be able to name a type. A page of another type at its end MUST give a hint and MUST NOT show the relation on its side. A type that is not in the space MUST NOT give a hint.

#### Scenario: A supplier that is a product
- **GIVEN** a property supplier that leads to organisations and is called "Products" on the other side
- **WHEN** a page names a product there
- **THEN** it is stored, the answer says that this is no organisation, and the other page does not list it under "Products"

#### Scenario: A type came from another space
- **GIVEN** the pages of the types product and organisation, copied into a new space
- **WHEN** a product there names an organisation
- **THEN** it fits, although the ids are others

### Requirement: An edit says which page it changes
A change of a relation from the other side SHALL say before the save which page it changes, and whether that page loses its yes by it.

#### Scenario: A person adds a page from the other side
- **GIVEN** an approved page of a variety without a grower
- **WHEN** a person adds it on the page of Ana
- **THEN** they are told first that the page of the variety changes and waits for a new yes. After that only this page has a new version

#### Scenario: The other page changed meanwhile
- **WHEN** someone else changed the page of the variety after the person saw it
- **THEN** the change is joined if it touches another part, or both are shown, and nothing is lost
