# Spec Delta

## Purpose

How a page tells which pages point to it, which exact versions it rests on, and through which chain it became stale.

## ADDED Requirements

### Requirement: A page knows who links to it
A page SHALL tell which pages link to it, each with the words as they stand there. A link counts for the page that it opens for a reader, by the same rule. A link that could mean several pages MUST NOT be counted for one of them.

#### Scenario: A page is linked by its name
- **GIVEN** three pages with `[[Black Krim]]`, and a page with that title
- **WHEN** someone opens it
- **THEN** all three are named, and opening the link in each leads to this page

#### Scenario: A second page gets the same name
- **GIVEN** a page with links to it by name
- **WHEN** another page gets the same title, equally near
- **THEN** neither of the two claims the link, and the page that holds it says that two are meant

#### Scenario: The page comes later
- **GIVEN** a link to a name that no page has
- **WHEN** someone makes a page with that name
- **THEN** the new page names the link at once, although the page that holds it did not change

#### Scenario: The page moves
- **WHEN** a page moves to another address
- **THEN** the links to it by its older address are still counted

### Requirement: A page knows what rests on it
A page SHALL tell the exact versions that its newest version rests on, and which facts and pages rest on it, each with the version that they saw. This SHALL be kept apart from links by name, because only it can make something stale.

#### Scenario: Someone wants to change a price
- **GIVEN** a price on which two pages and one other fact rest
- **WHEN** someone asks what rests on it
- **THEN** all three are named, with the version of the price that each saw

#### Scenario: Only a link
- **GIVEN** a page that links to another, and does not rest on it
- **WHEN** the other one changes
- **THEN** the first one is not stale

### Requirement: A stale page shows the way to the cause
For a stale page or fact the answer SHALL give a shortest way to a source that moved or is missing, with the version that was seen and the one there is now. It MUST call the same things stale as the rule of the capability `staleness` does. Whoever may see a list of what is stale SHALL be told whether it is complete.

#### Scenario: The cause is two steps away
- **GIVEN** a report that rests on a margin, which rests on a price
- **WHEN** the price changes
- **THEN** the report is stale, and shows margin and price with "saw 1, now 2"

#### Scenario: Facts rest on each other
- **GIVEN** two facts that rest on each other, one of them on a source that moved
- **WHEN** someone asks why each is stale
- **THEN** both get an answer in time, and no way goes in a circle

#### Scenario: A source moved to another address
- **WHEN** a source moves without a new version
- **THEN** nothing above it becomes stale

#### Scenario: A new page stands at the old address
- **GIVEN** a source that moved away, and a new page at its old address
- **WHEN** the new page changes
- **THEN** what rests on the moved source is not stale, and is not named at the new page

#### Scenario: The rule and the index are compared
- **GIVEN** random chains with changes, moves and missing sources
- **WHEN** the index and the rule both say what is stale
- **THEN** they name the same facts

### Requirement: A page that cannot be seen is not named
Links, sources and chains SHALL name only what the asker may read and a list may show. What is left out for this reason SHALL be counted as "something that is not shown", without its name or title.

#### Scenario: A draft links to a page
- **GIVEN** a draft that waits for a yes and links to a page
- **WHEN** someone opens that page
- **THEN** the draft is not among the links, and its title is nowhere

#### Scenario: A source is in the trash
- **GIVEN** a page that rests on another one, which is in the trash
- **WHEN** someone asks what it rests on
- **THEN** the source is named with its version, and as being in the trash
