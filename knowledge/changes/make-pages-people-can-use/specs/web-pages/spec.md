# Spec Delta

## MODIFIED Requirements

### Requirement: A new page opens at once
"New page" SHALL open one window. It says where the page goes, which a person can change there, and offers an empty page and the templates, each with one press. The window MUST know the page beside which someone pressed the plus. With the alt key held, an empty page SHALL open at once, without the window. A page without a title is called "Untitled", and the box for its title is empty. Whoever may only read sees no way to make a page. Nothing is offered that the app cannot do yet.

#### Scenario: An empty page opens at once
- **WHEN** Ana holds the alt key while she presses "New page", and types "Coffee list"
- **THEN** the page is open after that press, nobody asked for a name, and what she types is its title

#### Scenario: The menu for a new page
- **WHEN** Ana presses "New page" while she reads the shop
- **THEN** a window says "New page in Shop" and "Begin with", and has "Empty page", "Meeting notes", "Decision", "How we do it" and "Collection", each with a few words that say what it brings

#### Scenario: The box to find makes a page
- **WHEN** Ana types words there that no page has
- **THEN** "New page" with these words stands below what was found. Enter in the box makes no page before a second Enter

#### Scenario: A person chooses another place
- **GIVEN** the window for a new page in Shop
- **WHEN** Ana presses "Shop", then "Spaces, on its own", and then "Empty page"
- **THEN** the new page lies beside the first places, and not in Shop

#### Scenario: A page did not come to be
- **WHEN** the server refuses the new page
- **THEN** the window stays open and says why

### Requirement: Work that follows a page starts where a person thinks of it
If work can follow a page, a person who may write SHALL be able to start it on that page, from the box to find, and in the list of that kind of work, with one line that says what it is about. After that the page of the new work SHALL open. A refusal MUST NOT lose the line.

#### Scenario: Work starts from its page
- **GIVEN** a page whose steps have a yes
- **WHEN** Ana presses "Start work" there, and writes "Release 14"
- **THEN** the page of the new work opens, the box is gone, and the keyboard is on that page. Before the steps had a yes, "Start work" did not stand there

#### Scenario: Work starts from the box to find
- **WHEN** Ana types "release 15" there, and the title of a page that work can follow has the word "release"
- **THEN** "Start “release 15”" stands first with "It follows How we release". Enter in the box only goes to it, also while the key is held down, and a second Enter starts it

#### Scenario: Work starts in the list of its kind
- **WHEN** Ana presses "New" in the list of this work
- **THEN** the same line asks what it is, and the new work lies in that list
