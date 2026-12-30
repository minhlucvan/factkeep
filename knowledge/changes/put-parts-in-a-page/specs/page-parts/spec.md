# Spec Delta

## ADDED Requirements

### Requirement: A part stands in the text of a page
A paragraph with one link whose title begins with `part:` SHALL be a part: it names a place and says whether a table, tasks or a list of pages is shown. A title that this program cannot read in full MUST leave it a plain link.

#### Scenario: A table between two paragraphs
- **GIVEN** a page with text, a part that shows the varieties as a table, and more text
- **WHEN** the page is opened in the editor
- **THEN** the part is a thing of its own between both texts, with its place, its kind and its view

#### Scenario: A title that nobody here knows
- **WHEN** the title names an unknown word, a word twice, or no known thing to show
- **THEN** the link is shown as a link, and saving the page keeps it as it is

### Requirement: A table can show one kind
A part with `kind` SHALL show only the pages of that kind among those of its place. The kind is named by the word that a page has for its own kind, or by its address. A word that names no kind here MUST be refused with the names that are near.

#### Scenario: A table of one kind
- **GIVEN** a place with recipes and suppliers, and a page with a part for that place that says `kind: recipe`
- **WHEN** the page is opened, also with a view, and also part by part
- **THEN** the recipes of that place are the rows, and nothing else is

#### Scenario: A table of a kind that has no page here
- **WHEN** the part names a kind of the space that no page of the place has
- **THEN** the table is empty, and no error is shown

### Requirement: A round trip changes nothing
Opening and saving a page with parts and tabs MUST NOT change a byte that nobody touched.

#### Scenario: Another part of the page is changed
- **GIVEN** a page with parts and tabs, written in several ways
- **WHEN** someone changes only the first paragraph
- **THEN** all other bytes are the same

#### Scenario: A new part is read again
- **WHEN** someone adds a part or a tab, with quotation marks and brackets in its name, and the page is read again
- **THEN** it is the same part, and the text around it is as before

### Requirement: Taking a part off takes only the view
Taking a part out of a page MUST NOT change or remove any page or task that it showed.

#### Scenario: A person takes the table off
- **GIVEN** a space with twelve pages and a part that shows them
- **WHEN** a person takes the part off and saves
- **THEN** all twelve pages stand as before, and the space has one new version without the part

### Requirement: The page of a part is no row
A page whose text has a part with `whole` SHALL NOT stand among the rows of a list.

#### Scenario: Tasks have a page of their own
- **GIVEN** a space with two pages, and a page below it whose part says `whole`
- **WHEN** someone asks for the rows of the space
- **THEN** only the two pages are there

### Requirement: Headings can be tabs
A heading that ends with `<!-- tab -->` SHALL be a tab for the editor, without this mark in its words.

#### Scenario: A page with two tabs
- **WHEN** a page has two such headings and one without the mark
- **THEN** the two are tabs, the third is a heading, and no mark stands in any words
