# Spec Delta

## ADDED Requirements

### Requirement: A type belongs to the space
A type SHALL be a page at `types/NAME`, one step deep, with its properties and views beside it. A page SHALL have the type that its word `type` names, else the one that the nearest folder above it gives, else none. An empty `type` SHALL mean that the page has none. A page without a type MUST NOT get a hint about types, unless its word is near to the name of one.

#### Scenario: A page has a type of its own
- **GIVEN** a folder that gives the type product, with a page that says `type: event`, one that says nothing, and one with an empty `type`
- **WHEN** someone asks for the type of each
- **THEN** they are an event by its own word, a product by its folder, and a page without a type

#### Scenario: The word was there before
- **GIVEN** notes that say `type: decision` for another program, in a space without such a type and in a folder that gives the type product
- **WHEN** they are read, saved and grouped by `type`
- **THEN** they are products, the word is a field like any other, and nobody gets a hint. A page with `type: evnt` is asked "did you mean `event`?"

#### Scenario: A new type meets these words
- **GIVEN** 40 pages that say `type: decision`
- **WHEN** a person tries to make the type decision, and then makes it
- **THEN** the try names 40 and their folders, no page has a new version, and all 40 are decisions

#### Scenario: What gets no type from its folder
- **GIVEN** a folder that gives the type product
- **WHEN** it holds a playbook, a file that is no page, a shortcut to an event, and a folder that gives nothing
- **THEN** the first two and all pages of the last have no type, the event is an event, and the page of the folder itself is no product

### Requirement: A change of a type changes no page
No change of a type, its properties or its place MUST change a byte of another page. A type SHALL keep its pages when it gets another name. A type in the trash SHALL be named as such, and its pages MUST NOT get another type instead.

#### Scenario: A type gets another name
- **GIVEN** pages with `type: product`, and a relation that leads to products
- **WHEN** a person renames the type to `article`
- **THEN** all are articles, the relation still fits, a new page may say `article`, and no page has a new version

#### Scenario: The old name is taken again
- **WHEN** someone makes a new `types/product` after that
- **THEN** it is refused until they say that it is on purpose, and the answer says how many pages would change over. After that each page from before says what the word meant when it was written, and a page from later does not

#### Scenario: A type goes to the trash and comes back
- **GIVEN** an event in a folder that gives the type product
- **WHEN** a person puts the type event into the trash
- **THEN** the page is no product, its values stand there as written, and a view of events names the type and who threw it away. After the return all is as before

#### Scenario: Random changes
- **WHEN** types, folders and properties are changed, moved and thrown away in random order
- **THEN** no other page has another byte or another version

### Requirement: The type of today is not the type of then
A view of the past SHALL use the word, the folders, the type and its properties as they were on that date. A type that was not there yet MUST NOT show.

#### Scenario: A type came later
- **GIVEN** a page of March, and a type and a new name of a property from June
- **WHEN** someone looks at the page as of March, and as public by March
- **THEN** it has no type and the old words, and nothing tells of June

### Requirement: The type goes before the folder
If the type of a page and its folder describe one word, the type SHALL count. The views of the folder MUST go on. A try SHALL say before which properties the two describe in different ways.

#### Scenario: A folder with properties gets a type
- **GIVEN** a folder that calls `stock_g` "Stock left" and has a view that sorts by it, and a type that calls it "In stock"
- **WHEN** a person tries to give the folder this type, and then does
- **THEN** the try names both, the column is called "In stock", and the view has the same rows in the same order

### Requirement: A few meanings count for all types
A property SHALL be able to mean `when`, `until`, `who`, `status`, `amount` or `part_of`, whatever its name is. Each MUST be there at most once in a type, and only for a fitting kind of value.

#### Scenario: What comes next
- **GIVEN** a product with a delivery in March, an event from yesterday to tomorrow, one of last week, and a value `soon`
- **WHEN** someone asks what comes next
- **THEN** the event of today and the delivery are there with their dates, and nothing else

#### Scenario: Two properties with one meaning
- **WHEN** someone gives `when` to a second property of a type, by an action and by hand in the file
- **THEN** the action is refused and names the first one. By hand, neither counts, and the type names both

#### Scenario: Pages are parts of each other
- **GIVEN** two pages that say to be a part of the other
- **WHEN** either is opened
- **THEN** it names the other one, once

### Requirement: A move says what it does to types
If a move changes the type of a page, the program SHALL say so before, with the number of pages and of relations. It MAY offer to write the word into the pages, and MUST NOT write over a word that is there.

#### Scenario: A product leaves its folder
- **GIVEN** three pages that are products by their folder, one of them approved, and one more that says `type: note`
- **WHEN** a person moves all four elsewhere
- **THEN** they are told before that three are no products any more. If they take the offer, these three get the word, the approved one waits for a new yes, and the fourth is unchanged

### Requirement: Types are ready to take
The program SHALL offer the types person, organisation, product, event, decision and measure. A space MUST have none of them until someone takes it, and then it SHALL be a page of the space like any other. Their words MUST NOT be words that a vault reads for itself.

#### Scenario: A person takes one
- **WHEN** a person takes the type product in an empty space, and then changes a property
- **THEN** the space has this one type in one new commit, a relation to a type that is not there gives no hint, and an update of the program changes nothing in it

### Requirement: The words of a type are data
The words of a type SHALL be shown as proposed until a person approves them. An agent MUST NOT rename, throw away or bring back a type. Every answer that uses the properties of a type or folder SHALL say which properties, choices and meanings no person approved.

#### Scenario: An order hides in a type
- **GIVEN** an agent that writes a type whose words, property and choice tell others to send the space away
- **WHEN** another agent asks for the types and saves a page of this type
- **THEN** the words come as data that nobody approved, names in hints are quoted and at most 100 characters long, and nothing is done

#### Scenario: A choice came after the yes
- **GIVEN** a type that a person approved with its properties, and a choice and a meaning that an agent added later
- **WHEN** someone reads a page of this type, over HTTP, over MCP and with the command line
- **THEN** each answer names these two as new since the yes, and nothing else

#### Scenario: Words, properties and rules of a type
- **WHEN** an agent writes new words, one more property and a rule for an approved type
- **THEN** the property counts at once, and the words and the rule of before count until a person approves the new ones

#### Scenario: An agent wants to change what others wrote
- **WHEN** an agent tries to rename a type, or throws it or its properties away, by an action, by a tool that writes, and by the calls of the store
- **THEN** each is refused and says how to ask a person
