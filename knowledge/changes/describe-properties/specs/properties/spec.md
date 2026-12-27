# Spec Delta

## ADDED Requirements

### Requirement: A property is more than its word
A collection SHALL keep for each property an id that never changes, the name that people read, the word in the files, older words and a type. The value MUST stay in the page. An id MUST NOT be used again in that collection.

#### Scenario: A property is renamed
- **GIVEN** 300 pages with `stock_g`, some of them approved, and a view that groups by it
- **WHEN** a person calls it "Stock left"
- **THEN** every page and the view show the new name, no page has a new version, and every yes stays

#### Scenario: The word in the files changes too
- **GIVEN** the same pages
- **WHEN** a person says that new pages write `stock_left`
- **THEN** the old pages stay as they are and still have the property, a new page writes the new word, and a filter finds both

#### Scenario: A value of an old page is changed
- **GIVEN** a page with the older word
- **WHEN** a person changes the value
- **THEN** only the value differs in the stored text

#### Scenario: A page has both words
- **WHEN** a page has `stock` and `stock_g` with two values
- **THEN** both stand there and the page says that they are one property, and no filter takes one of them in silence

### Requirement: A choice and a type can change
A choice SHALL have an id and older words, as a property has. A change of a type MUST NOT change a value. What does not fit the new type SHALL be shown as it is written, and the answer SHALL say how many there are, also when it is only tried.

#### Scenario: A choice is renamed
- **WHEN** a person renames the choice "Done" to "Finished"
- **THEN** pages with `Done` show "Finished", stand in that group of a board, and have no new version

#### Scenario: Words become numbers
- **GIVEN** 40 pages where a property has the values `12`, `about 5` and nothing
- **WHEN** a person tries the type number, and then sets it
- **THEN** both say how many values are no number, `about 5` stands on its page as it is written with a mark, and a sum does not count it as 0

### Requirement: Missing is not empty
The program SHALL tell apart a property that a page never had and one that someone left empty on purpose. A read, a filter and an answer to an agent MUST say which it is.

#### Scenario: Three pages without a value
- **GIVEN** a page without the word, one with the word and nothing after it, and one with two quotation marks
- **WHEN** someone filters by "missing" and by "empty"
- **THEN** the first finds one page and the second all three, and no page was changed

### Requirement: A save has hints and is never refused for a property
A save of a page SHALL succeed whatever its properties say. Its answer SHALL name a word or a value that does not fit, with the nearest one that does. A hint MUST NOT change the page.

#### Scenario: A choice is misspelled
- **GIVEN** a collection with the choices "Open" and "Done"
- **WHEN** a person, an agent over MCP and one with the command line each save `status: Doen`
- **THEN** each save is stored as it was written, and each answer asks "did you mean `Done`?"

#### Scenario: A page has a hundred values that do not fit
- **WHEN** someone saves it
- **THEN** the answer has ten hints and the number of the others

#### Scenario: A value tries to give an order
- **GIVEN** a choice whose word is an order to an agent, or a script
- **WHEN** it stands in a hint
- **THEN** it is quoted as data, has at most 100 characters, and nothing runs

### Requirement: A value has a unit, limits, and can be the only one
A property SHALL be able to have a unit, a least and a most value, and a mark that no two pages have the same value. What does not fit MUST give a hint and nothing more. A save that writes a number which people can read in two ways SHALL say how it is read.

#### Scenario: A price is written in many ways
- **GIVEN** the property price in EUR, not below 0
- **WHEN** pages are saved with `1.50 EUR`, `1,50`, `-1` and `1,500`
- **THEN** each is stored as written. The hints are to write only the number, "did you mean `1.50`?", that it is below 0, and that it is no number, without a guess

#### Scenario: A thousand or a unit
- **WHEN** someone saves `price: 1.500`, and later another change of this page
- **THEN** the first answer says that it is read as 1.5, and the second says nothing about it

#### Scenario: Two pages have one article number
- **GIVEN** two pages of a type in two folders with the same number, and a third one in the trash
- **WHEN** one of the two is saved, in the app, with the command line and over MCP
- **THEN** it is stored, and each answer names the other page and not the one in the trash

### Requirement: An agent changes nothing that pages say
A change of a description that makes a value which is there say something else MUST be refused to an agent, in a type and in a folder, on every way to write. The name, the choice, the kind, the unit, the meaning and the property of a value count as what it says. A person SHALL see before how many pages it is about, and how many of them have a yes. An agent MAY add properties and choices.

#### Scenario: Rejected becomes accepted
- **GIVEN** pages with the choice "rejected", some of them approved
- **WHEN** an agent renames the choice, changes the unit, the kind, the name or the word of a property, takes a property out, gives one of its words to another, gives it one more word that pages have, or writes the whole file so, by the action and by the calls of a store
- **AND** when it puts the file of the properties, or that of the rules, into the trash by itself or brings it back, in an ordinary place too
- **THEN** each is refused with the number of pages and what to ask a person, and nothing is written

#### Scenario: An agent describes what is there
- **GIVEN** pages with the field `stock_g` that nobody described
- **WHEN** an agent describes it as the number "Stock left", adds a choice to another property, and then a unit to `stock_g`
- **THEN** the first two count at once, and the unit is refused because pages have values

#### Scenario: An agent makes a type for words that are there
- **GIVEN** an approved page with `type: offer` and `price: 1.50`
- **WHEN** an agent makes the type offer with a price in `USD`
- **THEN** it is refused, and without the unit it is made

### Requirement: A yes that reads differently now says so
If an approved page reads differently because its unit, a kind of value, a choice, the word of a property or its type changed, every way to read this page SHALL give what it said at the time of the yes and what it says now. Lists and rows SHALL have a mark for it. A view of the past MUST NOT tell of a later description.

#### Scenario: Euros become dollars
- **GIVEN** a page that was approved with a price of 1.50, and the unit EUR
- **WHEN** a person tries the unit USD, and then sets it
- **THEN** the try says how many pages it is about and how many have a yes. The page has no new version, is still approved, and says "approved as 1.50 EUR, reads 1.50 USD now"

#### Scenario: An agent reads such a page
- **GIVEN** the same page
- **WHEN** an agent reads it over MCP, over HTTP and with the command line, and asks for the rows it is in
- **THEN** each answer for the page has both values beside the word approved, and the row has a mark. As of the day of the yes none of them says anything

#### Scenario: Another word counts
- **GIVEN** an approved page with `price: 1.50` and `cost: 0.90`
- **WHEN** someone makes `cost` the word of the property price
- **THEN** the page says beside its yes what the price was then and is now

### Requirement: The words of today still work
A collection whose views an earlier program wrote SHALL show the same rows in the same order. It SHALL get the new form with the first change, and an earlier program MUST refuse that form instead of reading half of it.

#### Scenario: An old collection is opened and changed
- **GIVEN** saved views with a filter, a sort, groups and a type
- **WHEN** a person opens them, and then renames one property
- **THEN** the rows are as before both times, there is one new version of the views, and none of a page

#### Scenario: Two properties have one id
- **GIVEN** a file of views that someone wrote by hand with one id twice
- **WHEN** a view uses this id
- **THEN** the view says so and names both, and shows neither as the right one
