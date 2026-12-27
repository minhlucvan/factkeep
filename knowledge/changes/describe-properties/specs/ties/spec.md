# Spec Delta

## ADDED Requirements

### Requirement: A value in the text is tied to its property
A Markdown link to the word of a property on the same page, whose words are a value of it, SHALL be a tie. The property SHALL hold the value. If all ways to read the words give another value, the page MUST say what the text and the property say, and MUST NOT choose. Words that cannot be read for sure MUST NOT be judged.

#### Scenario: The text says something else
- **GIVEN** a page with `price: 1.60`, the words `[1.50](#price)` in a sentence, a heading, a list and a table, and once in code
- **WHEN** it is saved in the app, with the command line and over MCP
- **THEN** it is stored as it was sent, and each answer says that the text says 1.50 four times and the property 1.60

#### Scenario: Numbers as people write them
- **GIVEN** the property 1.50 with the words `1,50`, and the property 1500 with `1.500`, `1,500`, `1 500` and `1'500`
- **WHEN** the pages are read
- **THEN** nothing is said. With the property 1.60, each of these words is named

#### Scenario: Words that nobody can read for sure
- **WHEN** a tie to a day says `11 April` or `04/11/2026`, or one to a number says `about 5` or another unit
- **THEN** nothing is said about it

#### Scenario: A heading has the same name
- **GIVEN** a page with the heading "Price", the link `[see the prices](#price)` and the tie `[1.50](#price)`
- **WHEN** the price changes to 1.80
- **THEN** both links lead to the heading, the first keeps its words, and the second says 1.80

### Requirement: One change changes both
A change of a property SHALL change each tie that said the old value, in one version and in the way it was written. Every other tie of this property MUST stay and SHALL be named. A text that is saved whole MUST be stored as it was sent.

#### Scenario: A price changes
- **GIVEN** a page with `price: 1.50` and the ties `1,50`, `1.5` and `about two`
- **WHEN** a person, and then an agent, sets the property to 1.80
- **THEN** there is one new version with `1,80`, `1.8` and `about two`, the answer names the last, and no other byte differs

#### Scenario: Nobody can know how to write it
- **GIVEN** the property 40 and the tie `40`
- **WHEN** it becomes 40.5
- **THEN** the tie stays, and is named

#### Scenario: Someone changes the sentence meanwhile
- **GIVEN** a person who writes in the sentence with the tie
- **WHEN** another one changes the property, and both save
- **THEN** nothing is lost, and the page says so if the two do not agree

#### Scenario: Random numbers
- **WHEN** random numbers in five ways of writing are read, compared and changed
- **THEN** no two that agree are named, no changed tie says another number than its property, and two long numbers that differ in the last digit differ

### Requirement: The server guesses nothing from sentences
The program MUST NOT make a tie or a value out of words by itself. An agent MAY propose both, and the person SHALL see from which sentence it is.

#### Scenario: An agent finds a price
- **GIVEN** an approved page with "a pack costs 1.50 euro"
- **WHEN** an agent adds the property and the tie
- **THEN** the page waits for a new yes, and says that only a property and a tie were added, with the sentence
