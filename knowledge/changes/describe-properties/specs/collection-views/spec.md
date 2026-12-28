# Spec Delta

## ADDED Requirements

### Requirement: A view can ask with and, or and not
A view SHALL be able to join conditions with "and", "or" and "not", and to sort by several properties. It SHALL have at most 50 conditions in four levels. More MUST be refused with the limit.

#### Scenario: A question has several parts
- **GIVEN** pages with a status, a stock and a grower
- **WHEN** a view asks for those that are for sale, and have less than 100 or no stock said, and not from one grower
- **THEN** exactly these pages are there, sorted by the grower and then by the stock, the same in the app and in an answer to an agent

#### Scenario: A question without end
- **WHEN** someone saves a view with 51 conditions, or with five levels
- **THEN** it is refused, the message names the limit, and the view of before still works

### Requirement: A view shows a folder or a type
A view of a type SHALL show all pages of this type in the space, wherever they lie, with the same questions as a view of a folder.

#### Scenario: All products
- **GIVEN** products by their folder, one by its own word elsewhere, one in the trash, and an event in the folder of products
- **WHEN** a person opens the products, and an agent asks for the same rows with a condition
- **THEN** both get the same pages, with the one from elsewhere, and without the one in the trash and the event

#### Scenario: A page is changed in such a view
- **WHEN** a person changes a value of a page that lies in a folder where they may not write
- **THEN** it is refused as in that folder, and nothing is written

### Requirement: A view never looks empty by mistake
If a view asks for a property or a choice that is gone, it SHALL say so by name, and MUST NOT show an empty or a full table as its answer.

#### Scenario: A property was removed
- **GIVEN** a view that filters by "Stock left"
- **WHEN** a person removes this property, and another opens the view
- **THEN** the view names the property and who removed it, and shows the pages without this condition only after a press

#### Scenario: An agent asks such a view
- **WHEN** an agent asks for the rows of the view
- **THEN** it gets a refusal with the name of the property and what to do, and no rows

### Requirement: A view is shared, personal or in the address
A view SHALL be for everybody, for one person, or only in the address of the page. A person's own view MUST NOT change what others see. An address MUST NOT hold a view that its reader may not ask.

#### Scenario: Someone has a view of their own
- **WHEN** a person hides two columns for themself
- **THEN** another person sees all columns, the collection has no new version, and the first person finds their view on another computer

#### Scenario: A view is sent as a link
- **WHEN** a person changes a filter and sends the address
- **THEN** another person with a login for this space sees the same filter, and one without a login sees nothing of it

### Requirement: A yes covers the question and not the rows
A page MAY show a view inside its text. A yes SHALL cover the words of the page and the exact version of the question. The page MUST say beside the yes that the rows are not covered.

#### Scenario: Rows change
- **GIVEN** an approved page with a view inside
- **WHEN** a page in the view changes
- **THEN** the table shows it, and the page is still approved

#### Scenario: The question changes
- **WHEN** someone changes the filter of that view
- **THEN** the page asks for a new look and says which view changed. A change of another view of the same place asks for nothing

#### Scenario: A person says yes to such a page
- **WHEN** it asks for a yes
- **THEN** the question stands beside the yes in words, with the line that its rows can change

### Requirement: The lists of people, tasks and the journal keep views
The space SHALL keep views for the lists of its people, its tasks and its journal, with the same questions and limits as the views of a folder. Whoever may write in the space MAY change them. Nothing but views SHALL be kept there. They MUST NOT be a page, stand in a list or the news, or change what somebody may see in these lists.

#### Scenario: A view of the tasks
- **GIVEN** the list of tasks
- **WHEN** a person keeps a view "Mine" that shows what they asked for, in groups by state and without the column of the scope
- **THEN** another person finds the view, no list, search or count has one page more, and the view asks by the same words after a new start

#### Scenario: Something else is written there
- **WHEN** someone writes a property, an order of pages, a font or a column that this list does not have, by an action, by a push and by the calls of the store
- **THEN** each is refused with the columns that there are, and the views stay

#### Scenario: A view asks for how an agent stands
- **WHEN** someone keeps a view of the people that filters, sorts or groups by `now`
- **THEN** it is refused, because no one place says yet what this word means. A view that only hides the column is kept

#### Scenario: Two people change the views
- **WHEN** an agent and a person keep a view at the same moment, both from the version that they read
- **THEN** one is written, the other one is told that somebody was faster, and no view is lost

### Requirement: A person adds a property to a collection
A collection SHALL be able to get a property that no page has yet, with its name and its kind. This MUST NOT change a page. A word that a page of this collection has already, or that another property has or had, MUST be refused with its name.

#### Scenario: A new column
- **GIVEN** a folder of products without the word `shelf`
- **WHEN** a person adds the property "Shelf" for choices
- **THEN** the empty column is there for everybody, no page has a new version, and the first value is written as `shelf`

#### Scenario: The word is there
- **GIVEN** pages with the word `stock`, which nobody described, and a property that was called `left` before
- **WHEN** someone adds a property "Stock" or "Left"
- **THEN** both are refused, and the answer names what is there and how to describe it

### Requirement: What was seen can be taken back
When a person marks news as seen, the answer SHALL hold what counted before, and giving it back SHALL restore exactly that. It MUST NOT take away what the person has seen since.

#### Scenario: Undo
- **GIVEN** a person who has seen one of three changed pages
- **WHEN** they mark everything as seen, open another page that changes after that, and press "Undo"
- **THEN** the two that they had not seen are news again, the one from before is not, and neither is the page that they opened since

### Requirement: A new choice comes with its first page
A value and the new choice for it SHALL be written together or not at all. A word that is a choice already, or was one before, MUST NOT make a second one.

#### Scenario: Make "Frozen"
- **GIVEN** a column with the choices "Fresh" and "Dried"
- **WHEN** a person gives a page the new choice "Frozen"
- **THEN** the page has it and everybody is offered it, both in one write

#### Scenario: One half fails
- **WHEN** someone else changed the value of the page in between, or two people make the same choice at the same moment
- **THEN** in the first case neither the choice nor the value is written, and in the second there is one choice and both pages have it
