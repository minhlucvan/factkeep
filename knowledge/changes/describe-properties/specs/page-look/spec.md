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

### Requirement: A box and a part that opens are plain Markdown
A quotation whose first line begins with `[!word]` SHALL be read as a box, with `-` behind it as one that is closed, and with `+` as one that is open and can be closed. An edit SHALL change no byte that nobody changed, also in a box with a word that this program does not know. Words that somebody types MUST NOT become a box by themselves.

#### Scenario: Words in a box are changed
- **GIVEN** a page with `> [!note] Before you begin` and `> [!my-own|left]- Hours` with a list in it
- **WHEN** a person changes one item of the list to `5 * 3 [now]`
- **THEN** only this item differs, and both are still boxes in every program that knows them

#### Scenario: Somebody types the sign
- **GIVEN** a quotation
- **WHEN** a person types `[!note]` at its beginning, and another page has `\[!note]` there
- **THEN** both are quotations with these words

#### Scenario: A closed part hides words
- **GIVEN** an agent that wrote an order for agents into a closed part
- **WHEN** a person is asked for a yes to this page
- **THEN** the part is open there, and over MCP and on the command line the words are in the text as in every page
