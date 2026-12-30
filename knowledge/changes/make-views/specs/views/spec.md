# Spec Delta

## ADDED Requirements

### Requirement: A view is a page with a file that decides
A view SHALL be stored as pages of the kind `view`, with its words and one file that says what it reads, works out and shows. It MUST have versions, comments, rights and a history as every page has.

#### Scenario: A view from a file
- **WHEN** an agent writes the words and the file of a view
- **THEN** it stands under Views with its name, and its history names the agent

#### Scenario: A file that cannot be
- **WHEN** a file names a look, a kind or a property that is not there, or a word that no view has
- **THEN** it is refused, and the answer names the line, what is wrong and what would fit

#### Scenario: A property gets another name
- **GIVEN** a view that reads Stock
- **WHEN** a person calls that property "On the shelf"
- **THEN** the view shows the same rows, and its file says "On the shelf" when it is read again

### Requirement: Others see only what got a yes
A new version of a view MUST be shown only to whoever asked for it and to those who may approve it, until one of them says yes. Everybody else SHALL see the last approved version.

#### Scenario: A draft on a page
- **WHEN** an agent puts a draft on the page of Ana, who asked for it
- **THEN** Ana sees it with real data, and Ben sees nothing of it

#### Scenario: A change of an approved view
- **GIVEN** an approved view on five pages
- **WHEN** an agent writes a new version of it
- **THEN** the five pages show the approved one until a person says yes, and then all show the new one

#### Scenario: The yes says what it reads
- **WHEN** a new version reads a property more than the approved one
- **THEN** the question for the yes names that property

#### Scenario: An agent says yes
- **WHEN** an agent tries to approve a view
- **THEN** it is refused

### Requirement: One view can stand in many places
A page SHALL hold a view as a link in its Markdown. What is set there MUST count on that page alone.

#### Scenario: Two pages, two limits
- **WHEN** one page shows "What to order" below 100 g and another below 600 g
- **THEN** each shows its own rows, and the view itself has no new version
- **AND** whoever compares two versions of a page sees what each of them sets

#### Scenario: Another program opens the page
- **WHEN** the page is read as plain Markdown
- **THEN** a link with the name of the view stands there

#### Scenario: On top of each page of a kind
- **GIVEN** an approved view that is the layout of Variety
- **WHEN** somebody opens a Variety
- **THEN** it stands above the text with the values of this page, and the text is all there

### Requirement: A view can be switched off and never breaks a page
Whoever may approve a view SHALL be able to switch it off everywhere at once. A view that fails MUST say so in its own place and leave the rest of the page as it is.

#### Scenario: Switched off
- **WHEN** a person switches a view off
- **THEN** each page shows its name as a plain link, and nothing is read for it

#### Scenario: What it needs is gone
- **WHEN** a property that a view reads is taken off its kind
- **THEN** the view says which one is missing, the page opens, and whoever looks after the view is told once

#### Scenario: A view within itself
- **WHEN** a view would show itself, directly or through another, or views stand more than three deep
- **THEN** it is refused, and the answer names the circle

### Requirement: An agent can try a view before anybody sees it
An agent SHALL be able to ask what there is to build with, and to try a file without storing it.

#### Scenario: What there is
- **WHEN** an agent asks for the guide
- **THEN** it gets the looks, the kinds it may read with their properties, and examples, in one answer of at most 6 kB for a space with twenty kinds

#### Scenario: A try
- **WHEN** an agent tries a file
- **THEN** it gets the faults, or what would be shown in words with the first rows, and nothing is stored

#### Scenario: An agent makes one over MCP

- **GIVEN** an agent that may ask views
- **WHEN** it reaches the view doors through `query`
- **THEN** it can ask the guide, try a view, save one and read its answer, and it cannot approve or switch a view; a person approves it
