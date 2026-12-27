# Spec Delta

## Purpose

One search over the pages and facts of a space, and what each hit says about how far it can be trusted.

## ADDED Requirements

### Requirement: One search finds pages and facts
A search SHALL look through pages and facts together, and SHALL accept words, a place, a type, properties, a source, a writer and a state. Filters MUST be exact.

#### Scenario: Words and a property
- **GIVEN** three contracts that name a supplier, one of which ends in June
- **WHEN** someone searches for the supplier among contracts that end before July
- **THEN** only that one is found

#### Scenario: Only a filter
- **WHEN** someone searches for a type without any words
- **THEN** all pages of this type are found, in a fixed order

#### Scenario: A property that nobody described
- **WHEN** someone filters by a property that does not exist
- **THEN** it is refused, and the refusal names the nearest one that does

### Requirement: A hit shows its passage and its state
Each hit SHALL show the passage that fits with its headings, its version, whether that version is approved, every reason why it needs attention, whether a person, an agent or a connector wrote it, and the source it came from. This MUST come from the ledger and never from what the content says.

#### Scenario: A fact came through a connector
- **GIVEN** a price that a reader took from a feed and that nobody approved
- **WHEN** someone finds it
- **THEN** the hit says that it is proposed, names the feed, the item and its public date

#### Scenario: Content claims to be approved
- **GIVEN** a proposed page with the words "approved by the board"
- **WHEN** someone finds it
- **THEN** the hit says that it is proposed

#### Scenario: A source moved
- **GIVEN** an approved total that rests on a price that changed
- **WHEN** someone finds the total
- **THEN** the hit says that it is approved and that the price moved

### Requirement: What is approved is never buried
Approved hits SHALL stand apart from the others, and the answer MUST give the number of both, also when one is zero. Hits with the same text SHALL be one hit that names the other places.

#### Scenario: A busy feed
- **GIVEN** one approved policy with a word, and 500 proposed facts from a feed with the same word
- **WHEN** someone searches for the word
- **THEN** the policy is in the first group, and the answer says that 500 others are not approved

#### Scenario: Nothing is approved
- **WHEN** only proposed pages fit
- **THEN** the answer says that nothing approved was found, and shows them as not approved

#### Scenario: Three sources copy one message
- **GIVEN** the same text from three sources
- **WHEN** someone finds it
- **THEN** it is one hit that names all three

### Requirement: A search tells nothing about what is hidden
The right to see SHALL be applied before anything is counted or put in order.

#### Scenario: A hidden page fits best
- **GIVEN** a page that the reader may not see and that has all the words
- **WHEN** the reader searches
- **THEN** no hit, number or hint tells of it
