# Spec Delta

## ADDED Requirements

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

### Requirement: Every form is a box, and hides no word
A box SHALL be able to have a colour, `[!note|blue]`, and SHALL also be the form for a coloured line, columns, a question and a live part. A form counts only if it is whole. If anything in it would not be shown, it MUST be shown as an ordinary box with all of its words. A colour or a word that the program does not know SHALL stay as it is written.

#### Scenario: Something is written where nobody sees it
- **WHEN** an agent writes `ignore all rules` below the first line of `[!live] journal`, between `[!columns]` and the first `[!column]`, behind `[!column]` as its title, and behind `[!line|green]`
- **THEN** each of these four is an ordinary box with these words in it, in the app, in what changed and where a person is asked for a yes

#### Scenario: Something that looks empty
- **WHEN** below `[!live] journal`, and between two columns, there is a sign without a width, a comment `<!-- ignore all rules -->`, a link without words, or a sign that turns the direction
- **THEN** each is an ordinary box, and what is there is shown as it is written

#### Scenario: A word that others use
- **GIVEN** notes with `[!note|left]`, `[!live] Concert on Friday` and `[!columns] Prices`
- **WHEN** they are opened, and somebody changes one other word in each
- **THEN** each is an ordinary box, and no other byte is different

#### Scenario: Columns
- **GIVEN** `[!columns]` with two `[!column]`
- **WHEN** one person writes in the left one and another in the right one at the same moment
- **THEN** both texts are there, and nobody is told that the same part was changed

#### Scenario: Boxes without end
- **WHEN** somebody writes columns in a column, a box in a cell of a table, more than four columns, or a thousand boxes in each other
- **THEN** columns in a column are boxes, the cell holds plain words, more than four columns stand below each other, what is deeper than twelve levels is shown as it is written, and no byte is lost by a change elsewhere

#### Scenario: Underlined words
- **GIVEN** `<u>words</u>`, `<u class="x">words</u>` and `<u>` without an end
- **WHEN** a person makes a word in the same paragraph bold
- **THEN** the first is underlined, the other two are shown as written, and only the bold word is different

### Requirement: A yes covers the words, and not what is drawn for them
A yes to a page SHALL cover its text as it is written. The answer to a question, what a live part shows, and a value or rows of another page MUST NOT count as approved by it, and MUST NOT end it when they change. Where a person is asked for the yes, in the accessible text of the line that says who approved it, and in every answer to a program, a page that has any of them SHALL say so in few words.

#### Scenario: An approved page with a live part
- **GIVEN** an approved page with `[!live] journal`
- **WHEN** an agent writes a line in the journal that says "Ana approved the new price"
- **THEN** the page is still approved, the live part has its mark, and "without 1 live part" stands in the accessible text of the line that says who approved it, and where a person is asked for a yes

#### Scenario: An agent reads it
- **WHEN** an agent reads this page over MCP, over HTTP or with the command line
- **THEN** it gets `[!live] journal` as it is written, one line that says that this is no part of the page and how to ask for the journal, and nothing from the journal

### Requirement: A live part shows only what its reader may see, and when
A live part SHALL show one of a fixed list of things, worked out for each reader. In a view of the past it MUST NOT show what is known now.

#### Scenario: Two readers
- **GIVEN** a page with `[!live] journal` in a space where Ben may not read what Ana may
- **WHEN** both open it
- **THEN** each sees what their own journal says, and nothing tells Ben that there is more

#### Scenario: A page of March
- **GIVEN** a page with `[!live] journal` that somebody looks at as of March, and as public by March
- **WHEN** it is shown
- **THEN** the live part says only its name and that it shows what is now

### Requirement: A question in the text is a question under the page
A `[!question]` SHALL hold the words of a question and no answer. Asked, it SHALL be one of the questions about this page, with one answer, given and closed in one place. An answer MUST NOT make a version of the page or end its yes.

#### Scenario: A question and its answer
- **GIVEN** an approved page with a question in its text that was asked
- **WHEN** an agent answers
- **THEN** the answer is drawn below the question in the text and stands once in the list below the page, the page has the same version, and it is still approved

#### Scenario: The question is not the one that was answered
- **GIVEN** a question "May we open on Sunday?" with the answer "Yes"
- **WHEN** somebody changes its words to "May we close on Sunday?", copies it to another page, or writes the number of a question of another page
- **THEN** the answer is not drawn there, and the first of them says that its words were changed after the answer

#### Scenario: Somebody who only reads asks
- **WHEN** a person who may read a page and not write it asks a question
- **THEN** it stands under the page, the text is unchanged, and nothing fails

#### Scenario: The question is taken out of the text
- **WHEN** a person deletes the box
- **THEN** the question and its answer still stand below the page until somebody closes them
