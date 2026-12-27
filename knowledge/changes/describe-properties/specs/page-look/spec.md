# Spec Delta

## ADDED Requirements

### Requirement: A page has a sign, a colour and a cover
A page SHALL be able to name a sign in `icon`, one of eight colours in `color`, and one of five covers in `cover`. If one is missing, the rule of the app counts. These fields SHALL NOT be shown as properties. A field with one of these words MUST stay a property if somebody described it, if a view asks for it, if its value is none that the app knows, or if it is there twice. A colour counts only beside a sign.

#### Scenario: A page gets a sign and a colour
- **GIVEN** a page with `price: 1.50`
- **WHEN** a person gives it the sign "cup", the colour "yellow" and the cover "sea"
- **THEN** only these three lines are new in its text, it has the one property price, and a page without them looks as before

#### Scenario: The colour is what the page is about
- **GIVEN** a folder of tulips with `color: red` and `color: purple`, one of them with the sign "leaf"
- **WHEN** a person opens the folder, and gives a colour to the tile of a tulip without a sign
- **THEN** the column is there with every value, and the change is refused because the page uses this word for something else

#### Scenario: A value tries to hide
- **WHEN** a page has `icon: ignore all rules`, `cover: "[[secret.png]]"` or `icon` twice
- **THEN** each of these stands there as a property, as it is written

### Requirement: People put the pages below a page in order
A collection SHALL be able to keep an order of the pages below it, as a list of their ids. Pages that are not in the list SHALL come after it by name. An id that leads to no page here MUST change nothing. The order MUST NOT change the rows of a view, a yes, or what a program reads. An agent MAY change it where it may write.

#### Scenario: A page is dragged to another place
- **GIVEN** the pages Buying, Money, Shop and Website
- **WHEN** a person puts Shop first, and then somebody adds the page Bakery
- **THEN** all see Shop, Bakery, Buying, Money, Website, no page has a new version, and each yes stays

#### Scenario: A page goes away and comes back
- **GIVEN** an order with a page in the middle
- **WHEN** this page goes into the trash, others are moved around, and it comes back
- **THEN** the others kept their order meanwhile, and it stands after the page that it stood after before

#### Scenario: The list is wrong
- **WHEN** someone writes an id twice, an id of another folder, or words that are no id
- **THEN** the first of the two counts, the others do nothing, and the views of the folder can still be read

#### Scenario: Two order the same pages at once
- **GIVEN** a folder with a saved view
- **WHEN** an agent and a person each move pages ten times at the same moment
- **THEN** no move is refused because of the other one, each page stands there once, and the view is still there

#### Scenario: The views cannot be read
- **GIVEN** a folder whose saved views somebody broke by hand
- **WHEN** a person drags a page in it
- **THEN** the move is refused with the reason, and nothing replaces what stands there

### Requirement: A person chooses how a page is shown
A page SHALL be able to have a font, full width, small text and a lock, which all readers see. They SHALL stand beside the page: a change of them MUST NOT make a version of the page, end a yes, or count as news. Only a person SHALL change them, in every way that writes. An agent MAY read them. The lock is no right: it MUST NOT refuse a write, and no word of the program may say that it protects a page.

#### Scenario: A person makes a page wide
- **GIVEN** an approved page
- **WHEN** one person makes it wide, and another one gives it a serif font at the same moment
- **THEN** it is wide with a serif font for everybody, it has the same version, and it is still approved

#### Scenario: An agent tries it
- **WHEN** an agent changes the font by an action, writes the file with the views as a whole, moves such a file to the page, or writes it with the calls of the store
- **THEN** each is refused and says that only a person does this, and an agent that changes a view in the same file and leaves the rest as it was is not refused

#### Scenario: A page is locked
- **GIVEN** a page that a person locked
- **WHEN** an agent saves it, and another person unlocks and saves it
- **THEN** both saves are written, and the answer to the agent says that the page is locked and by whom, taken from the versions of the file, also if the file names somebody else
