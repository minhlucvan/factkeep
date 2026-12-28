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

### Requirement: A value in the text can be tied to another page
A link in the text to a property of another page, whose words are a value of it, SHALL be a tie to that page. It SHALL be judged like one to the same page, and nothing MUST be rewritten by itself. What a reader gets MUST NOT tell a page that they may not read from one that is not there. A view of the past SHALL compare with what the other page said then.

#### Scenario: The price of another page changes
- **GIVEN** the approved page `handbook/ordering` with `[1.50](../products/milk#price)`, and Milk with the price 1.50
- **WHEN** a person sets the price of Milk to 1.60
- **THEN** the answer names Ordering, which has no new version and keeps its yes. It says in the app, over HTTP, over MCP and with the command line that the text says 1.50 and Milk says 1.60, and Today names it once

#### Scenario: A reader may not see the other page
- **GIVEN** the same page, and a reader without a right to `products`
- **WHEN** they read Ordering, its line in a list, Today, and what a save with a guessed value answers
- **THEN** all of it is the same, byte for byte, as with a link to a page that never was

#### Scenario: The page is read as of a day
- **GIVEN** a price that changed in May, and became public in June
- **WHEN** someone reads Ordering as of April, and as public by the end of May
- **THEN** both compare with the price of before, and nothing tells of the new one

#### Scenario: The other page moves or goes away
- **WHEN** Milk moves, another page takes its address, it goes into the trash, or its price gets another word
- **THEN** the tie leads where every link in words leads. It says which page is meant, or that the page is in the trash, and it is never judged by a page that nobody meant

#### Scenario: The new value is only proposed
- **GIVEN** Ordering is approved and says 1.50, the approved Milk says 1.50, and an agent proposes 1.70 there
- **WHEN** someone reads Ordering in any way
- **THEN** 1.50 is shown and agrees, and 1.70 is nowhere but in "1.70 is proposed"

#### Scenario: Nobody approved the other page
- **GIVEN** the approved Ordering says 1.50, and Milk says 1.70 and was never approved
- **WHEN** someone reads Ordering in the app, over HTTP, over MCP or with the command line
- **THEN** 1.70 is shown, and beside it that nobody approved it

#### Scenario: The large value is not the one of the text
- **GIVEN** the approved Ordering says 1.50, and the approved Milk says 1.60
- **WHEN** a person opens Ordering and presses nothing
- **THEN** both can be read, as "1.60 (the text says 1.50)"

#### Scenario: A person takes the new value
- **WHEN** a person presses "take it from Milk"
- **THEN** Ordering gets one new version with the value that they saw, in which only the places differ that link there and said the same words. It waits for a new yes

#### Scenario: The other page changed before the press
- **GIVEN** a person who sees 1.60 from the second version of Milk
- **WHEN** a third version with 1.65 is approved, and then they press "take it from Milk"
- **THEN** nothing is written, and they see that Milk says 1.65 now
